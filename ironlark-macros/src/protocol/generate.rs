//! Generating the payload types from a mod's own file and the ones it borrows.
//!
//! prost is driven in memory: no `protoc` runs, nothing is written to disk, and
//! the generated code names the prost re-exported from `ironlark` so a mod's
//! `Cargo.toml` names no encoder.
//!
//! One call generates every schema at once, because a type in one package
//! referring to a type in another is written as a path relative to the
//! packages, and prost resolves that path from the package names rather than
//! from where the source is put. So each schema's types land in a module named
//! for its package's own segment, all of them siblings, which is the one layout
//! those paths are correct in.

use super::read::Schema;
use core::fmt;
use proc_macro2::{Ident, TokenStream};
use prost_build::{Config, Module};
use protox::prost_reflect::prost_types::field_descriptor_proto::Label;
use protox::prost_reflect::prost_types::{DescriptorProto, FileDescriptorProto};
use std::str::FromStr;

/// Where the generated code reaches prost and the well-known types. Both are
/// re-exports, so the only crate a mod depends on is `ironlark`.
const PROST: &str = "ironlark::prost";
const PROST_TYPES: &str = "ironlark::prost_types";

/// The messages of the platform schema, each with the path of its Rust type in the SDK.
const PLATFORM: [(&str, &str); 2] = [
    ("ironlark.Entity", "ironlark::Entity"),
    ("ironlark.SessionId", "ironlark::SessionId"),
];

/// One schema's generated types, in the module they land in.
pub(crate) struct Generated {
    pub(crate) module: Ident,
    pub(crate) types: TokenStream,
}

/// Generates the payload types for every schema in `schemas` and nothing else.
///
/// The platform schema and the well-known types are not among them: neither
/// mints a type here, and the platform's `Entity` is the SDK's own.
pub(crate) fn payloads(schemas: &[Schema]) -> Result<Vec<Generated>, Ungenerated> {
    let modules: Vec<Module> = schemas
        .iter()
        .map(|schema| Module::from_protobuf_package_name(schema.file.package_name()))
        .collect();
    let mut requested: Vec<(Module, FileDescriptorProto)> = schemas
        .iter()
        .zip(&modules)
        .map(|(schema, module)| {
            let mut file = schema.file.file_descriptor_proto().clone();
            for message in &mut file.message_type {
                carry_platform_present(message);
            }
            (module.clone(), file)
        })
        .collect();
    requested.extend(platform_messages(schemas));

    let mut config = Config::new();
    config.prost_path(PROST).prost_types_path(PROST_TYPES);
    for (message, rust) in PLATFORM {
        config.extern_path(format!(".{message}"), rust);
    }

    let generated = config
        .generate(requested)
        .map_err(|cause| Ungenerated::Prost {
            cause: cause.to_string(),
        })?;

    let mut out = Vec::with_capacity(schemas.len());
    for (schema, module) in schemas.iter().zip(&modules) {
        // A schema holding no message and no service generates no source, and it
        // still gets its module: one entry per schema in the order read is what
        // makes the first entry this mod's own rather than an owner's.
        let types = match generated.get(module) {
            Some(source) => {
                TokenStream::from_str(source).map_err(|cause| Ungenerated::NotRust {
                    cause: cause.to_string(),
                })?
            }
            None => TokenStream::new(),
        };
        out.push(Generated {
            module: schema.package.module().clone(),
            types,
        });
    }
    Ok(out)
}

/// Only the platform messages, thus `prost` knows the shape of a field of one
/// of their types. They are `extern`, thus `prost` makes no Rust type for them.
/// None when no schema imports the platform schema.
fn platform_messages(schemas: &[Schema]) -> Option<(Module, FileDescriptorProto)> {
    let pool = schemas.first()?.file.parent_pool();
    let messages: Vec<_> = PLATFORM
        .iter()
        .filter_map(|(message, _)| pool.get_message_by_name(message))
        .collect();
    let first = messages.first()?;
    let file = FileDescriptorProto {
        name: Some(first.parent_file().name().to_owned()),
        package: Some(first.package_name().to_owned()),
        message_type: messages
            .iter()
            .map(|message| message.descriptor_proto().clone())
            .collect(),
        syntax: Some("proto3".to_owned()),
        ..FileDescriptorProto::default()
    };
    Some((
        Module::from_protobuf_package_name(first.package_name()),
        file,
    ))
}

/// Marks each usual field of a platform type as `required`, also in an inner
/// message. Thus its Rust type is `Entity` and not `Option<Entity>`. A
/// field with `optional`, or a field in a `oneof`, keeps its `Option`.
fn carry_platform_present(message: &mut DescriptorProto) {
    for field in &mut message.field {
        let plain = field.label() == Label::Optional && field.oneof_index.is_none();
        let platform = field
            .type_name()
            .strip_prefix('.')
            .is_some_and(|name| PLATFORM.iter().any(|(message, _)| *message == name));
        if plain && platform {
            field.set_label(Label::Required);
        }
    }
    for nested in &mut message.nested_type {
        carry_platform_present(nested);
    }
}

/// Why a compiled `protocol.proto` yields no payload types.
pub(crate) enum Ungenerated {
    /// prost refused the descriptor.
    Prost { cause: String },
    /// prost produced something that is not Rust.
    NotRust { cause: String },
}

impl fmt::Display for Ungenerated {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Prost { cause } => write!(f, "the payload types were not generated: {cause}"),
            Self::NotRust { cause } => {
                write!(f, "the generated payload types are not Rust: {cause}")
            }
        }
    }
}

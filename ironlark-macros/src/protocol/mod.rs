//! Reading a mod's `protocol.proto`: the payload types and what they declare.
//!
//! One place compiles proto in this SDK, and it is here. The file is parsed by
//! [protox](https://docs.rs/protox), so no `protoc` and no C++ toolchain enters
//! the build of a mod or of this crate.
//!
//! A declaration sits on the payload's own schema. A message carrying
//! `option (ironlark.signal)` declares a signal; an `rpc` inside a `service`
//! declares a request, and the service's name says which half answers it.
//! Everything else in the file is a plain type.

mod declaration;
mod generate;
mod items;
mod options;
mod read;
mod schema;

use proc_macro2::TokenStream;
use read::Declarations;
use syn::LitStr;

const SCHEMA: &str = "protocol.proto";

/// A mod's protocol: what it declares, and the types that travel.
pub(crate) struct Protocol {
    pub(crate) declarations: Declarations,
    /// The prost types, one entry per schema read: this mod's own, then each
    /// one it borrows from.
    pub(crate) payloads: Vec<generate::Generated>,
}

/// The types and the declarations of the `protocol.proto` in the folder of `manifest`. Nothing
/// when the mod has no `protocol.proto`.
pub(crate) fn beside(manifest: &LitStr) -> syn::Result<TokenStream> {
    let directory = std::env::var("CARGO_MANIFEST_DIR").map_err(|_| {
        syn::Error::new(
            manifest.span(),
            "CARGO_MANIFEST_DIR is unset; build with cargo",
        )
    })?;
    let written = std::path::Path::new(&manifest.value()).with_file_name(SCHEMA);
    let Some(written) = written.to_str() else {
        return Err(syn::Error::new(
            manifest.span(),
            "the manifest path is not UTF-8",
        ));
    };
    if !std::path::Path::new(&directory).join(written).is_file() {
        return Ok(TokenStream::new());
    }
    let schema = LitStr::new(written, manifest.span());
    let protocol = read_protocol(&schema)?;
    items::expand(&schema, &protocol.declarations, protocol.payloads)
}

/// Reads the `protocol.proto` named by `lit`, resolved against the directory
/// holding the `Cargo.toml` of the crate being built — the same rule the
/// manifest path follows, which is what lets one file serve both halves.
///
/// One compile answers both halves of the job: the descriptor pool it leaves
/// behind carries the custom options the declaration table is read from, and
/// the file descriptor in it is what prost generates the types from.
pub(crate) fn read_protocol(lit: &LitStr) -> syn::Result<Protocol> {
    let directory = std::env::var("CARGO_MANIFEST_DIR").map_err(|_| {
        syn::Error::new(lit.span(), "CARGO_MANIFEST_DIR is unset; build with cargo")
    })?;
    let path = std::path::Path::new(&directory).join(lit.value());

    let compiler = schema::compile(&path).map_err(|cause| refuse(lit, cause))?;
    let pool = compiler.descriptor_pool();
    let file = compiler
        .files()
        .find(|file| !file.is_import())
        .and_then(|file| pool.get_file_by_name(file.name()))
        .ok_or_else(|| refuse(lit, format!("{} compiled to nothing", path.display())))?;

    let declarations = read::declarations(&pool, &file).map_err(|cause| refuse(lit, cause))?;
    let payloads = generate::payloads(&declarations.schemas).map_err(|cause| refuse(lit, cause))?;
    Ok(Protocol {
        declarations,
        payloads,
    })
}

/// A compile-time refusal reads as an error on the path the author wrote, which
/// is the one span a proto fault has in Rust source.
fn refuse(lit: &LitStr, cause: impl core::fmt::Display) -> syn::Error {
    syn::Error::new(lit.span(), cause.to_string())
}

#[cfg(test)]
mod tests;

use super::component_write::{WrittenField, write_type};
use super::mint::mint;
use crate::code_blocks::CodeBlock;
use crate::component_blocks::{ComponentBlock, Start};
use crate::component_rules;
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Ident, LitStr};

/// The names that a component cannot use as the name of its `mod`.
const ROOT_MODULES: [&str; 6] = [
    "sound",
    "archetype",
    "model",
    "animation",
    "state_machine",
    "component",
];

/// The items of the components that a mod declares in its manifest or its code. Each component
/// has an item in `component`, and a `mod` with its `Fields`, its `Write` and a name for each field.
pub(super) fn components(
    manifest: &LitStr,
    blocks: &[&ComponentBlock],
) -> syn::Result<Option<TokenStream>> {
    if blocks.is_empty() {
        return Ok(None);
    }
    let generated = generate(manifest, blocks, DeclaredBy::Mod)?;
    let items = generated.iter().map(|component| &component.item);
    let modules = generated.iter().map(|component| &component.module);
    Ok(Some(quote! {
        /// The components this mod declares, one item each.
        pub mod component {
            #(#items)*
        }

        #(#modules)*
    }))
}

/// The components of the engine, with the `mod` of the fields of each component adjacent to its
/// item. The host knows a field of the engine by its Rust name, with `_` and not `-`.
pub(crate) fn engine_components(blocks: &[CodeBlock]) -> syn::Result<TokenStream> {
    let origin = LitStr::new("the engine components of the SDK", Span::call_site());
    let blocks: Vec<&ComponentBlock> = blocks.iter().map(|code| &code.block).collect();
    let generated = generate(&origin, &blocks, DeclaredBy::Engine)?;
    let items = generated.iter().map(|component| &component.item);
    let modules = generated.iter().map(|component| &component.module);
    Ok(quote! {
        #(#items)*
        #(#modules)*
    })
}

/// Who declares a component. It tells where its item is, and the name of each field for the host.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DeclaredBy {
    Mod,
    Engine,
}

/// The item of one component, and the `mod` of its fields.
struct Generated {
    item: TokenStream,
    module: TokenStream,
}

fn generate(
    manifest: &LitStr,
    blocks: &[&ComponentBlock],
    declared_by: DeclaredBy,
) -> syn::Result<Vec<Generated>> {
    let ids: Vec<String> = blocks.iter().map(|block| block.id.clone()).collect();
    let minted = mint(manifest, "component", &ids)?;
    let refuse = |message: String| syn::Error::new(manifest.span(), message);
    let mut generated = Vec::with_capacity(blocks.len());
    for (component, block) in minted.iter().zip(blocks) {
        let item = &component.item;
        let name = component.name;
        let module = snake_name(name)
            .filter(|module| !ROOT_MODULES.contains(&module.to_string().as_str()))
            .ok_or_else(|| {
                refuse(format!(
                    "the component `{name}` reaches no module name of its own; rename it in {}",
                    manifest.value()
                ))
            })?;
        let field_ids: Vec<String> = block.fields.iter().map(|field| field.id.clone()).collect();
        let names = mint(manifest, "field", &field_ids)?;
        let mut members = Vec::with_capacity(block.fields.len());
        for field in &block.fields {
            members.push(snake_name(&field.id).ok_or_else(|| {
                refuse(format!(
                    "the field `{}` of the component `{name}` reaches no Rust name; rename it in {}",
                    field.id,
                    manifest.value()
                ))
            })?);
        }
        let value_types: Vec<TokenStream> = block
            .fields
            .iter()
            .map(|field| value_type(&field.start))
            .collect();
        let mut member_docs = Vec::with_capacity(block.fields.len());
        let mut defaults = Vec::with_capacity(block.fields.len());
        let mut reads = Vec::with_capacity(block.fields.len());
        let mut id_fns = Vec::with_capacity(block.fields.len());
        let mut id_fn_names = Vec::with_capacity(block.fields.len());
        let mut consts = Vec::with_capacity(block.fields.len());
        let mut written = Vec::with_capacity(block.fields.len());
        for (((field, minted), member), value_type) in block
            .fields
            .iter()
            .zip(&names)
            .zip(&members)
            .zip(&value_types)
        {
            let id_fn = quote::format_ident!("__{}_id", member);
            let start = start_value(&field.start);
            let wire_name = match declared_by {
                DeclaredBy::Mod => field.id.clone(),
                DeclaredBy::Engine => member.to_string(),
            };
            let constant = &minted.item;
            let read = match field.start {
                Start::Text(_) => quote! { |fields| fields.#member.clone() },
                _ => quote! { |fields| fields.#member },
            };
            let docs = field_docs(&field.docs, &field.id, name);
            member_docs.push(docs.clone());
            defaults.push(quote! { #member: #start });
            reads.push(quote! {
                #member: <#value_type as ::ironlark::FieldType>::from_value(values.next()?)?
            });
            id_fns.push(quote! {
                fn #id_fn() -> ::ironlark::Result<::ironlark::FieldId> {
                    ::ironlark::state! {
                        static ID: ::core::option::Option<::ironlark::FieldId> =
                            ::core::option::Option::None;
                    }
                    ::ironlark::protocol::resolve_field_once::<Fields>(&ID, #wire_name)
                }
            });
            let example = match declared_by {
                DeclaredBy::Mod => TokenStream::new(),
                DeclaredBy::Engine => field_example(&module, constant, &wire_name),
            };
            consts.push(quote! {
                #docs
                #example
                #[allow(non_upper_case_globals)]
                pub const #constant: ::ironlark::DeclaredField<Fields, #value_type> =
                    ::ironlark::DeclaredField::declared(
                        #wire_name,
                        #id_fn,
                        #read,
                        |fields, value| fields.#member = value,
                    );
            });
            id_fn_names.push(id_fn);
            written.push(WrittenField {
                member,
                id: &field.id,
                value_type,
                docs: &field.docs,
            });
        }
        let copy = !block
            .fields
            .iter()
            .any(|field| matches!(field.start, Start::Text(_)));
        let derive_copy = copy.then(|| quote! { Copy, });
        let fields_path = match declared_by {
            DeclaredBy::Mod => quote! { super::#module },
            DeclaredBy::Engine => quote! { #module },
        };
        let component_docs = component_docs(&block.docs, name, declared_by);
        let module_doc = format!("The fields of the component `{name}`.");
        let fields_doc = format!(
            "All the fields of the component `{name}`. Its default has the start value of each \
             field."
        );
        let example = match declared_by {
            DeclaredBy::Mod => TokenStream::new(),
            DeclaredBy::Engine => copy_example(item, name, &members),
        };
        let count = written.len();
        let write = write_type(name, &written, &example);
        generated.push(Generated {
            item: quote! {
                #component_docs
                #example
                #[derive(Clone, Copy)]
                pub struct #item;

                impl ::ironlark::DeclaredComponent for #item {
                    type Fields = #fields_path::Fields;
                    type Write<Op> = #fields_path::Write<Op>;

                    fn write<Op>(entity: ::ironlark::Entity, operation: Op) -> Self::Write<Op> {
                        #fields_path::Write {
                            entity,
                            values: [const { ::core::option::Option::None }; #count],
                            operation,
                        }
                    }
                }
            },
            module: quote! {
                #[doc = #module_doc]
                #example
                pub mod #module {
                    #[doc = #fields_doc]
                    #example
                    #[derive(Clone, #derive_copy Debug, PartialEq)]
                    pub struct Fields {
                        #(#member_docs pub #members: #value_types,)*
                    }

                    impl ::core::default::Default for Fields {
                        fn default() -> Self {
                            Self { #(#defaults,)* }
                        }
                    }

                    impl ::ironlark::ComponentFields for Fields {
                        fn component() -> ::ironlark::Result<::ironlark::ComponentId> {
                            ::ironlark::state! {
                                static ID: ::core::option::Option<::ironlark::ComponentId> =
                                    ::core::option::Option::None;
                            }
                            ::ironlark::protocol::resolve_component_once(&ID, #name)
                        }

                        fn field_ids() -> ::ironlark::Result<::std::rc::Rc<[u32]>> {
                            ::ironlark::state! {
                                static IDS: ::core::option::Option<::std::rc::Rc<[u32]>> =
                                    ::core::option::Option::None;
                            }
                            ::ironlark::protocol::field_ids_once(&IDS, &[#(#id_fn_names),*])
                        }

                        fn from_values(
                            values: &mut dyn ::core::iter::Iterator<Item = ::ironlark::server::Value>,
                        ) -> ::core::option::Option<Self> {
                            ::core::option::Option::Some(Self { #(#reads,)* })
                        }

                        type Values = [::core::option::Option<::ironlark::server::Value>; #count];
                    }

                    #(#id_fns)*

                    #(#consts)*

                    #write
                }
            },
        });
    }
    Ok(generated)
}

/// The `#[doc]` lines of a field name: the `///` lines of the code block, or one line that tells
/// the field and its component.
fn field_docs(docs: &[String], field: &str, component: &str) -> TokenStream {
    if docs.is_empty() {
        let doc = format!(
            "The field `{field}` of the component `{component}`. `Entity::field` reads it, and \
             `Entity::set_field` writes it."
        );
        return quote! { #[doc = #doc] };
    }
    quote! { #(#[doc = #docs])* }
}

/// The `#[doc]` lines of a component item: the `///` lines of the code block, or one line that
/// tells how a mod uses the component.
fn component_docs(docs: &[String], component: &str, declared_by: DeclaredBy) -> TokenStream {
    if !docs.is_empty() {
        return quote! { #(#[doc = #docs])* };
    }
    let whose = match declared_by {
        DeclaredBy::Mod => "this mod declares",
        DeclaredBy::Engine => "the engine gives",
    };
    let doc = format!(
        "The component `{component}` that {whose}. Give it to `Entity::set_component` to write \
         its fields, to `Entity::get_component` to read them, or to `with` of a read by state."
    );
    quote! { #[doc = #doc] }
}

/// An example for a page of a component of the engine: a read of all its fields from one entity,
/// and a write of all of them on a second entity.
fn copy_example(item: &Ident, component: &str, members: &[Ident]) -> TokenStream {
    let sets: String = members
        .iter()
        .map(|member| format!("\n        .{member}(fields.{member})"))
        .collect();
    let example = format!(
        "```\n\
         use ironlark::server::prelude::*;\n\
         \n\
         // The second entity gets all fields of `{component}` of the first entity, in one\n\
         // read and one write. `engine` comes from the `prelude`.\n\
         async fn copy(from: Entity, to: Entity) -> Result<()> {{\n    \
             let fields = from.get_component(engine::{item}).await?;\n    \
             to.set_component(engine::{item}){sets}\n        \
                 .await\n\
         }}\n\
         ```"
    );
    doc_lines(&example)
}

/// An example for the page of one field of a component of the engine.
fn field_example(module: &Ident, constant: &Ident, field: &str) -> TokenStream {
    let example = format!(
        "```\n\
         use ironlark::server::prelude::*;\n\
         \n\
         // The second entity gets the `{field}` of the first entity. `engine` comes from the\n\
         // `prelude`.\n\
         async fn copy(from: Entity, to: Entity) -> Result<()> {{\n    \
             let value = from.field(engine::{module}::{constant}).await?;\n    \
             to.set_field(engine::{module}::{constant}, value).await\n\
         }}\n\
         ```"
    );
    doc_lines(&example)
}

/// One `#[doc]` line for each line of `text`, after an empty line.
fn doc_lines(text: &str) -> TokenStream {
    let lines = text.lines();
    quote! { #[doc = ""] #(#[doc = #lines])* }
}

/// The blocks of the code, after a check of each name. A name obeys the rules of a component
/// name. It is not two times in the code, or in the code and in the manifest.
pub(super) fn code_components<'a>(
    manifest: &LitStr,
    from_manifest: &[ComponentBlock],
    blocks: &'a [CodeBlock],
) -> syn::Result<Vec<&'a ComponentBlock>> {
    let mut read: Vec<&ComponentBlock> = Vec::with_capacity(blocks.len());
    for CodeBlock { block, span } in blocks {
        component_rules::component_id(&block.id)
            .map_err(|problem| syn::Error::new(*span, problem))?;
        if from_manifest.iter().any(|held| held.id == block.id) {
            return Err(syn::Error::new(
                *span,
                format!(
                    "the component `{}` is in {} and in this block; declare it in one of the two",
                    block.id,
                    manifest.value()
                ),
            ));
        }
        if read.iter().any(|held| held.id == block.id) {
            return Err(syn::Error::new(
                *span,
                format!("the component `{}` has two blocks; write one", block.id),
            ));
        }
        read.push(block);
    }
    Ok(read)
}

/// A declared name as a Rust module or member name: its words joined by `_`.
fn snake_name(name: &str) -> Option<Ident> {
    let mut reached = name.replace('-', "_");
    if reached.starts_with(|c: char| c.is_ascii_digit()) {
        reached.insert(0, '_');
    }
    syn::parse_str::<Ident>(&reached).ok()
}

/// The plain Rust type a field holds.
fn value_type(start: &Start) -> TokenStream {
    match start {
        Start::Number(_) => quote! { f32 },
        Start::Boolean(_) => quote! { bool },
        Start::Text(_) => quote! { ::std::string::String },
        Start::Vec3(_) => quote! { ::ironlark::Vec3 },
        Start::Quat(_) => quote! { ::ironlark::Quat },
        Start::Rgba(_) => quote! { ::ironlark::Rgba },
    }
}

/// The start value of a field, as a Rust expression.
fn start_value(start: &Start) -> TokenStream {
    match start {
        Start::Number(number) => quote! { #number },
        Start::Boolean(flag) => quote! { #flag },
        Start::Text(text) => quote! { ::std::string::String::from(#text) },
        Start::Vec3([x, y, z]) => quote! { ::ironlark::Vec3 { x: #x, y: #y, z: #z } },
        Start::Quat([x, y, z, w]) => quote! { ::ironlark::Quat { x: #x, y: #y, z: #z, w: #w } },
        Start::Rgba([r, g, b, a]) => quote! { ::ironlark::Rgba { r: #r, g: #g, b: #b, a: #a } },
    }
}

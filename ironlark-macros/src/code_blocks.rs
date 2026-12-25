//! The `component` blocks of `declares!`: a component declared in code, with the names that a
//! manifest block of the same component gives.

use crate::component_blocks::{ComponentBlock, FieldBlock, Start};
use crate::component_rules;
use proc_macro2::Span;
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{
    Attribute, Expr, ExprArray, ExprLit, ExprUnary, Ident, Lit, Meta, MetaNameValue, Token, Type,
    UnOp, braced,
};

/// One `component` block, and where it is in the code.
pub(crate) struct CodeBlock {
    pub(crate) block: ComponentBlock,
    pub(crate) span: Span,
}

/// One field as the code writes it: `drop_height: f32 = 1.5`.
struct CodeField {
    docs: Vec<String>,
    name: Ident,
    kind: Type,
    start: Expr,
}

impl Parse for CodeField {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let docs = doc_lines(input)?;
        let name = Ident::parse_any(input)?;
        input.parse::<Token![:]>()?;
        let kind = input.parse()?;
        input.parse::<Token![=]>()?;
        let start = input.parse()?;
        Ok(Self {
            docs,
            name,
            kind,
            start,
        })
    }
}

/// The lines of the `///` comments above an item. A different attribute is an error.
fn doc_lines(input: ParseStream) -> syn::Result<Vec<String>> {
    let mut lines = Vec::new();
    for attribute in input.call(Attribute::parse_outer)? {
        let line = match &attribute.meta {
            Meta::NameValue(MetaNameValue {
                path,
                value:
                    Expr::Lit(ExprLit {
                        lit: Lit::Str(text),
                        ..
                    }),
                ..
            }) if path.is_ident("doc") => text.value(),
            _ => {
                return Err(syn::Error::new_spanned(
                    attribute,
                    "a block of `declares!` accepts only `///` comments above a component or a \
                     field",
                ));
            }
        };
        lines.push(line);
    }
    Ok(lines)
}

impl Parse for CodeBlock {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let docs = doc_lines(input)?;
        let word = Ident::parse_any(input)?;
        if word != "component" {
            return Err(syn::Error::new(
                word.span(),
                format!("a block of `declares!` starts with `component`, not `{word}`"),
            ));
        }
        let name = Ident::parse_any(input)?;
        let content;
        braced!(content in input);
        let fields = Punctuated::<CodeField, Token![,]>::parse_terminated(&content)?;
        let id = id_of(&name)?;
        component_rules::field_count(&id, fields.len())
            .map_err(|problem| syn::Error::new(name.span(), problem))?;
        let mut read: Vec<FieldBlock> = Vec::with_capacity(fields.len());
        for field in fields {
            let field_id = id_of(&field.name)?;
            component_rules::field_id(&field_id)
                .map_err(|problem| syn::Error::new(field.name.span(), problem))?;
            if read.iter().any(|held| held.id == field_id) {
                return Err(syn::Error::new(
                    field.name.span(),
                    format!("the component `{id}` writes the field `{field_id}` two times"),
                ));
            }
            let start = start_of(&field.kind, &field.start)?;
            read.push(FieldBlock {
                id: field_id,
                start,
                docs: field.docs,
            });
        }
        Ok(Self {
            block: ComponentBlock {
                id,
                fields: read,
                docs,
            },
            span: name.span(),
        })
    }
}

/// The `id` that a Rust name gives: each `_` becomes `-`.
fn id_of(name: &Ident) -> syn::Result<String> {
    let written = name.unraw().to_string();
    let id = written.replace('_', "-");
    if component_rules::field_id(&id).is_ok() {
        Ok(id)
    } else {
        Err(syn::Error::new(
            name.span(),
            format!(
                "`{written}` gives the id `{id}`; write the name in lowercase words joined by \
                 single `_`, starting with a letter, such as `drop_height`"
            ),
        ))
    }
}

/// The start value of a field of the type `kind`.
fn start_of(kind: &Type, start: &Expr) -> syn::Result<Start> {
    let type_name = match kind {
        Type::Path(path) if path.qself.is_none() => path
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string()),
        _ => None,
    };
    let wrong = |shape: &str| {
        syn::Error::new_spanned(start, format!("a field of this type starts at {shape}"))
    };
    match type_name.as_deref() {
        Some("f32") => number(start).map(Start::Number),
        Some("bool") => match start {
            Expr::Lit(ExprLit {
                lit: Lit::Bool(flag),
                ..
            }) => Ok(Start::Boolean(flag.value)),
            _ => Err(wrong("`true` or `false`")),
        },
        Some("String") => match start {
            Expr::Lit(ExprLit {
                lit: Lit::Str(text),
                ..
            }) => {
                let text = text.value();
                component_rules::text(&text).map_err(|problem| {
                    syn::Error::new_spanned(start, format!("the start value {problem}"))
                })?;
                Ok(Start::Text(text))
            }
            _ => Err(wrong("a text in quotes, such as `\"idle\"`")),
        },
        Some("Vec3") => numbers(start).map(Start::Vec3),
        Some("Quat") => numbers(start).map(Start::Quat),
        Some("Rgba") => numbers(start).map(Start::Rgba),
        _ => Err(syn::Error::new_spanned(
            kind,
            "the type of a field is `f32`, `bool`, `String`, `Vec3`, `Quat` or `Rgba`",
        )),
    }
}

/// A number with a point, such as `1.5`, `-2.0` or `0.5_f32`.
fn number(start: &Expr) -> syn::Result<f32> {
    let (negative, literal) = match start {
        Expr::Unary(ExprUnary {
            op: UnOp::Neg(_),
            expr,
            ..
        }) => (true, expr.as_ref()),
        other => (false, other),
    };
    let read = match literal {
        Expr::Lit(ExprLit {
            lit: Lit::Float(float),
            ..
        }) if matches!(float.suffix(), "" | "f32") => float.base10_parse::<f32>().ok(),
        _ => None,
    };
    match read {
        Some(read) if read.is_finite() => Ok(if negative { -read } else { read }),
        _ => Err(syn::Error::new_spanned(
            start,
            "a field of this type starts at a number with a decimal point, such as `1.5`",
        )),
    }
}

/// A list of numbers, such as `[0.0, 1.0, 0.0]`.
fn numbers<const N: usize>(start: &Expr) -> syn::Result<[f32; N]> {
    let Expr::Array(ExprArray { elems, .. }) = start else {
        return Err(syn::Error::new_spanned(
            start,
            format!("a field of this type starts at a list of {N} numbers"),
        ));
    };
    if elems.len() != N {
        return Err(syn::Error::new_spanned(
            start,
            format!("a field of this type starts at a list of {N} numbers"),
        ));
    }
    let mut read = [0.0; N];
    for (slot, item) in read.iter_mut().zip(elems.iter()) {
        *slot = number(item)?;
    }
    Ok(read)
}

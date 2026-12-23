//! The components of the `component` blocks, as data in a section of the `.wasm` file of a half.
//! The engine reads the section before it starts the half.
//!
//! One part of the section has the form number `1` (8 bits), then the quantity of components
//! (16 bits). Each component has its `id`, then the quantity of fields (8 bits). Each field has
//! its `id`, its type (8 bits) and its start value. An `id` has its length (8 bits) and its
//! UTF-8 text. Each number of more than 8 bits has its low 8 bits first.

use crate::component_blocks::{ComponentBlock, Start};
use proc_macro2::TokenStream;
use quote::quote;

const SECTION: &str = "ironlark-components";
const FORM: u8 = 1;

/// The `static` that puts `blocks` into the section. `None` when there is no block.
pub(crate) fn section(blocks: &[&ComponentBlock]) -> syn::Result<Option<TokenStream>> {
    if blocks.is_empty() {
        return Ok(None);
    }
    let mut bytes = vec![FORM];
    push_count(&mut bytes, blocks.len())?;
    for block in blocks {
        push_text(&mut bytes, &block.id)?;
        bytes.push(byte_count(block.fields.len())?);
        for field in &block.fields {
            push_text(&mut bytes, &field.id)?;
            push_start(&mut bytes, &field.start)?;
        }
    }
    let length = bytes.len();
    Ok(Some(quote! {
        #[used]
        #[cfg_attr(target_arch = "wasm32", unsafe(link_section = #SECTION))]
        static __IRONLARK_COMPONENTS: [u8; #length] = [#(#bytes),*];
    }))
}

fn push_start(bytes: &mut Vec<u8>, start: &Start) -> syn::Result<()> {
    match start {
        Start::Number(number) => {
            bytes.push(0);
            bytes.extend(number.to_le_bytes());
        }
        Start::Boolean(flag) => {
            bytes.push(1);
            bytes.push(u8::from(*flag));
        }
        Start::Text(text) => {
            bytes.push(2);
            let length = u16::try_from(text.len()).map_err(|_| too_long())?;
            bytes.extend(length.to_le_bytes());
            bytes.extend(text.as_bytes());
        }
        Start::Vec3(numbers) => {
            bytes.push(3);
            numbers
                .iter()
                .for_each(|number| bytes.extend(number.to_le_bytes()));
        }
        Start::Quat(numbers) => {
            bytes.push(4);
            numbers
                .iter()
                .for_each(|number| bytes.extend(number.to_le_bytes()));
        }
        Start::Rgba(numbers) => {
            bytes.push(5);
            numbers
                .iter()
                .for_each(|number| bytes.extend(number.to_le_bytes()));
        }
    }
    Ok(())
}

pub(crate) fn push_count(bytes: &mut Vec<u8>, count: usize) -> syn::Result<()> {
    let count = u16::try_from(count).map_err(|_| too_long())?;
    bytes.extend(count.to_le_bytes());
    Ok(())
}

pub(crate) fn push_text(bytes: &mut Vec<u8>, text: &str) -> syn::Result<()> {
    bytes.push(byte_count(text.len())?);
    bytes.extend(text.as_bytes());
    Ok(())
}

fn byte_count(count: usize) -> syn::Result<u8> {
    u8::try_from(count).map_err(|_| too_long())
}

fn too_long() -> syn::Error {
    syn::Error::new(
        proc_macro2::Span::call_site(),
        "a name or a list is too long for its section of the `.wasm` file",
    )
}

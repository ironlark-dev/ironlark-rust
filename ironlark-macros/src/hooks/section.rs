//! The hooks of the contract that a half has, as data in the section `ironlark-hooks` of its
//! `.wasm` file. The engine reads the section when it loads the half.
//!
//! The section has the form number `1` (8 bits), then the quantity of names (16 bits). Each name
//! has its length (8 bits) and its UTF-8 text. Each number of more than 8 bits has its low 8 bits
//! first.

use crate::code_section::{push_count, push_text};
use proc_macro2::TokenStream;
use quote::quote;

const SECTION: &str = "ironlark-hooks";
const FORM: u8 = 1;

pub(super) fn section(names: &[&str]) -> syn::Result<TokenStream> {
    let mut bytes = vec![FORM];
    push_count(&mut bytes, names.len())?;
    for name in names {
        push_text(&mut bytes, name)?;
    }
    let length = bytes.len();
    Ok(quote! {
        #[used]
        #[cfg_attr(target_arch = "wasm32", unsafe(link_section = #SECTION))]
        static __IRONLARK_HOOKS: [u8; #length] = [#(#bytes),*];
    })
}

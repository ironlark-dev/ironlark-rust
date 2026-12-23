//! The input of `hooks!` is the names of the hook functions. A client half can give a manifest path
//! before them.

use proc_macro2::Ident;
use syn::LitStr;
use syn::Token;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;

pub(super) struct List {
    pub(super) manifest: Option<LitStr>,
    pub(super) names: Vec<Ident>,
}

impl Parse for List {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let manifest = if input.peek(LitStr) {
            let path: LitStr = input.parse()?;
            input.parse::<Token![;]>()?;
            Some(path)
        } else {
            None
        };
        let names = Punctuated::<Ident, Token![,]>::parse_terminated(input).map_err(|cause| {
            syn::Error::new(
                cause.span(),
                "`hooks!` takes the names of the hook functions, as `hooks!(init, on_join)`",
            )
        })?;
        Ok(Self {
            manifest,
            names: names.into_iter().collect(),
        })
    }
}

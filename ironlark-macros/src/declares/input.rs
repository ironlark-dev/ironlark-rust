use crate::code_blocks::CodeBlock;
use crate::manifest::MANIFEST;
use syn::LitStr;
use syn::parse::{Parse, ParseStream};

/// The input of the macro: a manifest path if the manifest is not one folder above the half, then
/// the `component` blocks.
pub(super) struct Declares {
    pub(super) manifest: LitStr,
    pub(super) blocks: Vec<CodeBlock>,
}

impl Parse for Declares {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let manifest = if input.peek(LitStr) {
            let manifest: LitStr = input.parse()?;
            if !input.is_empty() {
                input.parse::<syn::Token![;]>().map_err(|_| {
                    syn::Error::new(
                        input.span(),
                        "`declares!` takes the manifest path, then `;` and `component` blocks",
                    )
                })?;
            }
            manifest
        } else {
            LitStr::new(MANIFEST, proc_macro2::Span::call_site())
        };
        let mut blocks = Vec::new();
        while !input.is_empty() {
            blocks.push(input.parse()?);
        }
        Ok(Self { manifest, blocks })
    }
}

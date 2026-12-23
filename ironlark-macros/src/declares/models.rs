use super::mint::mint;
use proc_macro2::TokenStream;
use quote::quote;
use syn::LitStr;

/// The `model` module: one item per model block, resolving its id once, and
/// equal to the `ModelId` it resolves to either way round.
pub(super) fn models(manifest: &LitStr, ids: &[String]) -> syn::Result<Option<TokenStream>> {
    let minted = mint(manifest, "model", ids)?;
    if minted.is_empty() {
        return Ok(None);
    }
    let items = minted.iter().map(|minted| {
        let item = &minted.item;
        let name = minted.name;
        let doc = format!("The model `{name}`, as `Entity::show_model` takes it.");
        quote! {
            #[doc = #doc]
            #[derive(Clone, Copy)]
            pub struct #item;

            impl ::ironlark::protocol::ShowableModel for #item {
                fn source(self) -> ::ironlark::protocol::ModelSource {
                    ::ironlark::protocol::ModelSource::Lazy(|| {
                        ::ironlark::state! {
                            static ID: ::core::option::Option<::ironlark::ModelId> =
                                ::core::option::Option::None;
                        }
                        ::ironlark::protocol::resolve_model_once(&ID, #name)
                    })
                }
            }

            impl ::core::cmp::PartialEq<::ironlark::ModelId> for #item {
                fn eq(&self, other: &::ironlark::ModelId) -> bool {
                    ::ironlark::protocol::is_model(*self, *other)
                }
            }

            impl ::core::cmp::PartialEq<#item> for ::ironlark::ModelId {
                fn eq(&self, other: &#item) -> bool {
                    ::ironlark::protocol::is_model(*other, *self)
                }
            }
        }
    });
    Ok(Some(quote! {
        /// The models this mod's manifest declares, one item each.
        pub mod model {
            #(#items)*
        }
    }))
}

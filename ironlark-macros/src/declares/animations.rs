use super::mint::mint;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, LitStr};

/// The animation constant that resolves `name` once, on its first play.
fn animation_item(item: &Ident, name: &str) -> TokenStream {
    let doc = format!(
        "The animation of the `[[declares.animation]]` block `{name}`, as `Entity::play_animation` \
         takes it, and `Entity::play_animation_blend` in a list."
    );
    quote! {
        #[doc = #doc]
        #[allow(non_upper_case_globals)]
        pub const #item: ::ironlark::protocol::Animation =
            ::ironlark::protocol::Animation::declared(#name, || {
                ::ironlark::state! {
                    static ID: ::core::option::Option<::ironlark::AnimationId> =
                        ::core::option::Option::None;
                }
                ::ironlark::protocol::resolve_animation_once(&ID, #name)
            });
    }
}

/// The `animation` module: one constant per `[[declares.animation]]` block, each resolving its
/// name once.
pub(super) fn animations(manifest: &LitStr, blocks: &[String]) -> syn::Result<Option<TokenStream>> {
    let declared = mint(manifest, "animation", blocks)?;
    if declared.is_empty() {
        return Ok(None);
    }
    let items = declared
        .iter()
        .map(|minted| animation_item(&minted.item, minted.name));
    Ok(Some(quote! {
        /// The animations this mod's manifest declares, one constant each.
        pub mod animation {
            #(#items)*
        }
    }))
}

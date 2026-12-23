use super::mint::Minted;
use proc_macro2::TokenStream;
use quote::quote;

pub(super) fn sound_impl(minted: &Minted<'_>) -> TokenStream {
    let item = &minted.item;
    let name = minted.name;
    quote! {
        impl ::ironlark::protocol::SoundSpec for sound::#item {
            const NAME: &'static str = #name;
        }

        impl ::ironlark::protocol::PlayableSound for sound::#item {
            fn source(self) -> ::ironlark::protocol::SoundSource {
                ::ironlark::protocol::SoundSource::Lazy(|| {
                    ::ironlark::state! {
                        static ID: ::core::option::Option<::ironlark::SoundId> =
                            ::core::option::Option::None;
                    }
                    ::ironlark::protocol::resolve_sound_once(&ID, #name)
                })
            }
        }
    }
}

/// An archetype item resolves its name once, on its first spawn, and keeps the id.
pub(super) fn archetype_impl(minted: &Minted<'_>) -> TokenStream {
    let item = &minted.item;
    let name = minted.name;
    quote! {
        impl ::ironlark::protocol::SpawnableArchetype for archetype::#item {
            fn source(self) -> ::ironlark::protocol::ArchetypeSource {
                ::ironlark::protocol::ArchetypeSource::Lazy(|| {
                    ::ironlark::state! {
                        static ID: ::core::option::Option<::ironlark::ArchetypeId> =
                            ::core::option::Option::None;
                    }
                    ::ironlark::protocol::resolve_archetype_once(&ID, #name)
                })
            }
        }
    }
}

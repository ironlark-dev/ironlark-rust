use super::animations::animations;
use super::components::{code_components, components, engine_components};
use super::input::Declares;
use super::mint::mint;
use super::models::models;
use super::sounds_and_archetypes::{archetype_impl, sound_impl};
use super::state_machines::state_machines;
use crate::code_blocks::CodeBlock;
use crate::code_section;
use crate::component_blocks::ComponentBlock;
use crate::manifest::read_manifest;
use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{ParseStream, Parser};

pub fn expand(input: TokenStream) -> TokenStream {
    match syn::parse2(input).and_then(generate) {
        Ok(tokens) => tokens,
        Err(refusal) => refusal.to_compile_error(),
    }
}

/// The items of the engine components, from `component` blocks of the same form as in `declares!`.
pub fn expand_engine(input: TokenStream) -> TokenStream {
    let blocks = |input: ParseStream| {
        let mut blocks = Vec::new();
        while !input.is_empty() {
            blocks.push(input.parse::<CodeBlock>()?);
        }
        Ok(blocks)
    };
    match blocks
        .parse2(input)
        .and_then(|blocks| engine_components(&blocks))
    {
        Ok(tokens) => tokens,
        Err(refusal) => refusal.to_compile_error(),
    }
}

fn generate(declares: Declares) -> syn::Result<TokenStream> {
    let manifest = &declares.manifest;
    let read = read_manifest(manifest)?;
    let protocol = crate::protocol::beside(manifest)?;
    let code_blocks = code_components(manifest, &read.components, &declares.blocks)?;
    let section = code_section::section(&code_blocks)?;
    let all_components: Vec<&ComponentBlock> = read.components.iter().chain(code_blocks).collect();

    let sounds = mint(manifest, "sound", &read.sounds)?;
    let archetypes = mint(manifest, "archetype", &read.archetypes)?;

    let sound_items = sounds.iter().map(|minted| {
        let item = &minted.item;
        let doc = format!(
            "The declared sound `{}`, as `audio::play` takes it.",
            minted.name
        );
        quote! {
            #[doc = #doc]
            #[derive(Clone, Copy)]
            pub struct #item;
        }
    });
    let sound_module = (!sounds.is_empty()).then(|| {
        quote! {
            /// The sounds this mod's manifest declares, one item each.
            pub mod sound {
                #(#sound_items)*
            }
        }
    });

    let archetype_items = archetypes.iter().map(|minted| {
        let item = &minted.item;
        let doc = format!(
            "The declared archetype `{}`, as `Entity::spawn` takes it.",
            minted.name
        );
        quote! {
            #[doc = #doc]
            #[derive(Clone, Copy)]
            pub struct #item;
        }
    });
    let archetype_module = (!archetypes.is_empty()).then(|| {
        quote! {
            /// The archetypes this mod's manifest declares, one item each.
            pub mod archetype {
                #(#archetype_items)*
            }
        }
    });

    let sound_impls = sounds.iter().map(sound_impl);
    let archetype_impls = archetypes.iter().map(archetype_impl);
    let models = models(manifest, &read.models)?;
    let animations = animations(manifest, &read.animations)?;
    let state_machines = state_machines(manifest, &read.state_machines)?;
    let components = components(manifest, &all_components)?;

    Ok(quote! {
        #[allow(non_upper_case_globals, dead_code)]
        const declares_is_written_two_times_in_this_mod: &str =
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", #manifest));

        #protocol

        #sound_module
        #archetype_module
        #models
        #animations
        #state_machines
        #components
        #section

        #(#sound_impls)*
        #(#archetype_impls)*
    })
}

#[cfg(test)]
mod tests {
    use super::expand;
    use quote::quote;

    #[test]
    fn a_component_in_the_manifest_and_in_a_block_does_not_compile() {
        let expanded = expand(quote! {
            "../ironlark/doctest/mod.toml";
            component fall { drop_height: f32 = 1.5 }
        })
        .to_string();
        assert!(
            expanded.contains("compile_error")
                && expanded.contains("the component `fall` is in ../ironlark/doctest/mod.toml"),
            "{expanded}"
        );
    }

    #[test]
    fn a_half_with_no_manifest_one_level_above_it_is_refused_naming_the_path_looked_at() {
        let expanded = expand(quote! {}).to_string();
        let looked_at = format!("cannot read {}/../mod.toml", env!("CARGO_MANIFEST_DIR"));
        assert!(
            expanded.contains("compile_error") && expanded.contains(&looked_at),
            "{expanded}"
        );
    }
}

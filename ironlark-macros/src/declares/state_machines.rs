use super::mint::mint;
use crate::state_machine_blocks::StateMachineBlock;
use proc_macro2::TokenStream;
use quote::quote;
use syn::LitStr;

/// The `state_machine` module: one enum per `[[declares.state-machine]]` block, named after the
/// machine, one variant per state, resolving the machine and its states once.
pub(super) fn state_machines(
    manifest: &LitStr,
    blocks: &[StateMachineBlock],
) -> syn::Result<Option<TokenStream>> {
    if blocks.is_empty() {
        return Ok(None);
    }
    let ids: Vec<String> = blocks.iter().map(|block| block.id.clone()).collect();
    let machines = mint(manifest, "state machine", &ids)?;
    let mut enums = Vec::with_capacity(blocks.len());
    for (machine, block) in machines.iter().zip(blocks) {
        let states = mint(manifest, "state", &block.states)?;
        let item = &machine.item;
        let name = machine.name;
        let variants = states.iter().map(|state| {
            let variant = &state.item;
            let state_name = state.name;
            quote! { #variant = #state_name }
        });
        enums.push(quote! {
            ::ironlark::__declared_state_machine!(#item, #name, [#(#variants),*]);
        });
    }
    Ok(Some(quote! {
        /// The state machines this mod's manifest declares, one enum each.
        pub mod state_machine {
            #(#enums)*
        }
    }))
}

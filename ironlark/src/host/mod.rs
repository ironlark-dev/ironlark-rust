//! The only code that uses the generated bindings of the contract. It has one
//! function for each function of the contract that the SDK uses. In a
//! `cargo test`, the test host gives the same functions with no host.

#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub mod bindings;
pub(crate) mod dispatch;
#[cfg(target_arch = "wasm32")]
pub(crate) mod glue;
pub(crate) mod log_bridge;
pub(crate) mod operation;

#[cfg(target_arch = "wasm32")]
#[path = "contract/mod.rs"]
mod calls;
#[cfg(not(target_arch = "wasm32"))]
#[path = "test_host/mod.rs"]
mod calls;

pub(crate) use calls::{
    audio, content, context, entity, entity_states, gamemode, log, map, player, request, resolve,
    screen_text, session, signal, spatial,
};

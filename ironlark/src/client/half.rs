//! The trait that [`hooks!`](super::hooks) makes for a client half. Each hook has an empty body.

use crate::context::Context;

#[doc(hidden)]
#[allow(async_fn_in_trait)]
pub trait ClientMod {
    async fn init() {}
    async fn on_tick(_ctx: Context, _dt: f32) {}
    #[doc(hidden)]
    async fn on_input(_ctx: Context, _hook: u32, _edge: super::input::InputEdge) {}
}

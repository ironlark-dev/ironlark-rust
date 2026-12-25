//! The functions that give the session `id` of a name, for the server half.
//!
//! An `id` is correct only in its session. Do not keep it after the session,
//! and do not put it in a message. Get the `id` one time, in
//! [`init`](crate::server::hooks) or at the first use, and keep it in
//! a [`State`](crate::State) cell. Each resolve is one operation in the host.
//! An `id` is `Copy`, and a comparison of two `id` values costs nothing. Thus
//! do not resolve a name in each tick.
//!
//! # The whole shape, once
//!
//! A mod writes a field of a component that a different mod declares. It finds the numbers
//! of the component and of the field at the start, keeps them, and writes with the numbers after
//! that.
//!
//! ```
//! // This line imports `Context`, `Player`, `Entity`, `Vec3`, `ComponentId`,
//! // `FieldId` and `resolve`.
//! use ironlark::server::prelude::*;
//!
//! // The mod finds them one time and keeps them for the session. The two `id` types are `Copy`.
//! ironlark::state! {
//!     static LIGHT: Option<(ComponentId, FieldId)> = None;
//! }
//!
//! ironlark::server::hooks!(init, on_interact);
//!
//! async fn init() {
//!     // The mod `acme:lamps` declares the component `bulb` with the field `glow`. The
//!     // number of a field is correct only in its component. Thus the mod finds the two
//!     // numbers and keeps them together.
//!     let bulb = match resolve::component("acme:lamps/component/bulb") {
//!         Ok(bulb) => bulb,
//!         Err(e) => {
//!             log::error!("this session has no bulb component: {e}");
//!             return;
//!         }
//!     };
//!     match resolve::field(bulb, "glow") {
//!         Ok(glow) => LIGHT.set(Some((bulb, glow))),
//!         Err(e) => log::error!("the bulb component has no glow field: {e}"),
//!     }
//! }
//!
//! async fn on_interact(
//!     _ctx: Context,
//!     _player: Player,
//!     target: Entity,
//!     _hit_point: Vec3,
//!     _distance: f32,
//! ) {
//!     // No look-up here. The mod found the `id` values in `init`.
//!     let Some((bulb, glow)) = LIGHT.get() else {
//!         return;
//!     };
//!     if let Err(e) = target.set_component_by_id(bulb).field(glow, 0.1).await {
//!         log::warn!("the door did not dim: {e}");
//!     }
//! }
//! ```
//!
//! # What comes through here, and what does not
//!
//! Most names do not come through here. A signal and a request are the
//! message types of the schema of the mod. Each verb on them gets the id of
//! the declared name. These verbs are `send`, `send_to`,
//! [`observe`](crate::protocol::SignalSpec::observe) and
//! [`respond`](crate::protocol::RequestSpec::respond).
//!
//! [`component`] and [`field`] name a world row and a path inside it. The
//! typed helpers on [`Entity`](crate::Entity) resolve the rows they cover
//! internally, so resolve by hand for a row those helpers do not cover.
//!
//! [`source`] names an enabled mod, and its answer is compared rather than
//! passed to a verb. It is how an
//! [`observe`](crate::protocol::SignalSpec::observe) handler decides whose
//! commands it obeys.
//!
//! [`sound`] is not a leftover. A mod's own sounds are minted from its
//! manifest, and [`audio::play`](super::audio::play) takes the minted item
//! directly. What has no item to be is another mod's sound, which this
//! manifest does not list, and a name settled at run time. That is what
//! this call is for.
//!
//! [`model`], [`animation`] and [`archetype`] are the same: a mod's own
//! models, their animations and its archetypes are minted items that
//! [`Entity::show_model`](crate::Entity::show_model),
//! [`Entity::play_animation`](crate::Entity::play_animation) and
//! [`Entity::spawn`](crate::Entity::spawn) take directly, and these three
//! reach another mod's.
//!
//! [`state_machine`] and [`state`] are the same for state machines. A mod's
//! own machines are minted enums that
//! [`Entity::enter_state`](crate::Entity::enter_state) and
//! [`Entity::current_state`](crate::Entity::current_state) take and answer
//! directly, and these two reach another mod's.

pub use crate::shared::resolve::{
    animation, archetype, component, field, model, sound, source, state, state_machine,
};

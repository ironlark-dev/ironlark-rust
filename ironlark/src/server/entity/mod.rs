//! Typed entity verbs over the host's generic set, re-exported into
//! [`server`](crate::server) and reached from there. A world verb needs a
//! session, so off the session target every one of them answers a typed error
//! saying so rather than pretending to have acted.

mod animation;
mod animation_play;
mod at_end;
mod body_models;
mod capped;
mod facing;
mod model;
mod played_animation;
mod shown_model;
mod spawn;
mod spawn_point;
mod state_machine;
mod value;

// Declared last: rustdoc lists the impl blocks of `Entity` in declaration order.
mod component;
mod component_by_id;
mod id;
mod number;
mod standard_rows;
mod verbs;

pub use crate::entity_states::{
    Ground, InStates, InStatesRead, Landing, StateMove, StateRow, StateRowRead, Travel,
};
pub use animation_play::AnimationPlay;
pub use at_end::AtEnd;
pub use body_models::BodyModels;
pub use component::WriteInput;
pub use component_by_id::ComponentWriteById;
pub use facing::Facing;
pub use number::Entity;
pub use played_animation::PlayedAnimation;
pub use shown_model::ShownModel;
pub use spawn::Spawn;
pub use spawn_point::SpawnPoint;
pub use value::{Field, Value};

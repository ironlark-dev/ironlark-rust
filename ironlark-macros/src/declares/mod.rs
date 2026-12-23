//! `declares!`: the names a manifest holds everything about, as items the
//! compiler checks.
//!
//! A sound, an archetype, a model, an animation and a state machine are the
//! five, because none carries a Rust type: a sound is a file, an archetype a row
//! of manifest fields, a model, an animation and a state machine a block each, so
//! the manifest is the whole of what each needs. Names that carry a payload type
//! live on the mod's own schema and reach Rust through [`crate::protocol`].

mod animations;
mod component_write;
mod components;
mod generate;
mod input;
mod mint;
mod models;
mod sounds_and_archetypes;
mod state_machines;

pub use generate::{expand, expand_engine};

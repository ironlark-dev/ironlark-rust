//! What the session's mods declare, on the player's machine: the same models
//! and rig-specs the server realm's own [`content`](crate::server::content)
//! reads.
//!
//! A client half lists here what a menu offers. Ids are this machine's own,
//! while a [`Model`](crate::Model)'s [`name`](crate::Model::name) is the same on
//! every peer, so a choice crosses to the server half as the name and becomes
//! an id through [`resolve::model`](crate::server::resolve::model) on that
//! half. Both lists are fixed
//! before any mod code runs; ask once and keep them.
//!
//! ```
//! // This line imports `Model`, `State` and `content`.
//! use ironlark::client::prelude::*;
//!
//! ironlark::state! {
//!     static MODELS: Vec<Model> = content::models();
//! }
//!
//! // The mod code finds the names that a menu shows while the player types.
//! fn matching(typed: &str) -> Vec<String> {
//!     MODELS.with_borrow_mut(|models| {
//!         models
//!             .iter()
//!             .filter(|model| model.name.contains(typed))
//!             .map(|model| model.name.clone())
//!             .collect()
//!     })
//! }
//! ```

pub use crate::shared::content::{models, rig_specs};

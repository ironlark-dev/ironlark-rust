//! What the session's mods declare: every model a body can show and every
//! rig-spec, as plain records, whichever mod declared them.
//!
//! This is where a mod turns for all of a kind. [`models`] answers every
//! [`Model`](crate::Model) with its number, its name, its rig-spec and the mod
//! that declared it, and [`rig_specs`] answers every
//! [`RigSpec`](crate::RigSpec). Nothing here is a method: a model's facts are
//! data on the record, and finding what fits a body is matching in the mod's
//! own code. [`resolve::model`](crate::server::resolve::model) is the door by
//! name into the same table, so the two never disagree.
//!
//! Both lists are fixed before any mod code runs and change only when the
//! session drops a mod. Ask once, keep the answer in a
//! [`State`](crate::State) cell, and read the cell on every press.
//!
//! ```
//! // This line imports `Model`, `ModelId`, `Entity`, `State` and `content`.
//! use ironlark::server::prelude::*;
//!
//! ironlark::state! {
//!     static MODELS: Vec<Model> = content::models();
//! }
//!
//! // The names of all models that agree with the rig of `worn`, for a log line.
//! fn fitting_names(worn: ModelId) -> Vec<String> {
//!     MODELS.with_borrow_mut(|models| {
//!         let Some(fit) = models.iter().find(|model| model.id == worn).map(|model| model.rig_spec) else {
//!             return Vec::new();
//!         };
//!         models
//!             .iter()
//!             .filter(|model| model.rig_spec == fit)
//!             .map(|model| model.name.clone())
//!             .collect()
//!     })
//! }
//! ```

pub use crate::shared::content::{models, rig_specs};

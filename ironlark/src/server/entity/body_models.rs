//! All models on one body.

use super::ShownModel;
use crate::ids::ModelId;

/// All models on one body: the model of the body, and the model that each mod
/// shows on it, newest first.
///
/// [`Entity::models`](crate::Entity::models) gives it.
/// [`own`](BodyModels::own) is the model that the body shows when no mod shows
/// a model on it. Each model that a mod shows on the body must map onto the
/// `rig-spec` of `own`. [`shown`](BodyModels::shown) has one
/// [`ShownModel`] for each mod that shows a model on the body. A removed entry
/// is not in it, and an entry of a mod that went out of the session is not in
/// it.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `Entity`, `BodyModels`, `SourceId` and `Result` come from the `prelude`.
/// // The model that a different mod shows on the `door`, if there is one.
/// async fn shown_by_others(door: Entity) -> Result<Option<ModelId>> {
///     let this_mod = SourceId::own()?;
///     let on_door: BodyModels = door.models().await?;
///     let other = on_door.shown.iter().find(|shown| shown.shown_by != this_mod);
///     Ok(other.map(|shown| shown.model))
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BodyModels {
    /// The model of the spawn of the body. If the spawn gave no model, the
    /// model of the archetype of the body.
    pub own: ModelId,
    /// The model that each mod shows on the body, newest first. The first
    /// entry is the model that the body shows.
    pub shown: Vec<ShownModel>,
}

impl BodyModels {
    /// The model that the body shows: the newest entry in
    /// [`shown`](BodyModels::shown). If `shown` is empty, it is
    /// [`own`](BodyModels::own).
    ///
    /// It gives the same model as
    /// [`Entity::current_model`](crate::Entity::current_model) gives at the
    /// time of the read.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // `declares!` makes `protocol::model::DoorBroken` from the model block
    /// // `id = "door-broken"` of the manifest. The real crate writes `mod protocol { ironlark::declares!(); }`.
    ///
    /// // The door shows the broken model. A different mod can show it too.
    /// async fn is_broken(door: Entity) -> Result<bool> {
    ///     let on_door = door.models().await?;
    ///     Ok(on_door.current() == protocol::model::DoorBroken)
    /// }
    /// ```
    ///
    /// # Speed
    ///
    /// No operation in the host.
    pub fn current(&self) -> ModelId {
        self.shown.first().map_or(self.own, |shown| shown.model)
    }
}

//! The models of a body: show a model on it, and read which models it has.

use super::{BodyModels, Entity, ShownModel};
use crate::error::Result;
use crate::ids::{ModelId, SourceId};
use crate::protocol::ShowableModel;

impl Entity {
    /// Shows a model on this body for all players. It replaces the model that
    /// this mod showed on the body before. It gives the [`ShownModel`] entry
    /// that it made, and [`ShownModel::withdraw`] removes that entry.
    ///
    /// Only the look changes. The body keeps the walk of the model of its
    /// archetype, and each animation on it continues.
    ///
    /// Many mods can show a model on one body. The newest entry shows. When a
    /// mod removes its entry, the next newest entry shows. The model of the
    /// spawn, which [`Spawn::model`](crate::server::Spawn::model) sets, shows
    /// only when no entry shows. When this mod shows the same model again, the
    /// body does not change, and the entry keeps its position below newer
    /// entries.
    ///
    /// A part that [`part`](Entity::part) gave before the change can refer to
    /// a part that the new model does not have. Get the part again. A component
    /// on a part stays when the new model has that part.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // `declares!` makes `protocol::model::DoorBroken` from the model block
    /// // `id = "door-broken"` of the manifest. The real crate writes `mod protocol { ironlark::declares!(); }`.
    /// // `Entity`, `ShownModel` and `Result` come from the `prelude`.
    /// async fn break_door(door: Entity) -> Result<ShownModel> {
    ///     door.show_model(protocol::model::DoorBroken).await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) for a name that no model
    /// block declares. Also for a model when its file did not load in this
    /// session.
    ///
    /// [`Refused`](crate::ErrorKind::Refused) for a body that shows no model.
    /// Also [`Refused`](crate::ErrorKind::Refused) for these conditions:
    ///
    /// - The archetype model of the body has no `skin`.
    /// - The model has no `skin`.
    /// - The model maps onto a different `rig-spec` than the archetype model.
    ///   The text gives the two `rig-spec` names.
    /// - This mod cannot write on the body. [`set_component`](Entity::set_component)
    ///   gives that rule.
    ///
    /// [`Gone`](crate::ErrorKind::Gone) for a body that is not in the world.
    ///
    /// # Speed
    ///
    /// One operation in the host. It waits for one frame of the world.
    pub async fn show_model(self, model: impl ShowableModel) -> Result<ShownModel> {
        let model = model.source().id()?;
        let shown_by = SourceId::own()?;
        crate::host::entity::show_model(self, model).await?;
        Ok(ShownModel {
            body: self,
            model,
            shown_by,
        })
    }

    /// The model that this body shows at this time. It is the newest model
    /// that a mod shows on the body. If no mod shows a model, it is the model
    /// of the spawn, or the model of the archetype. Each mod can read each
    /// body.
    ///
    /// The value is equal to the item that `declares!` makes for that model.
    /// Thus a mod reads the body, and does not keep a copy of the model that it
    /// shows. [`BodyModels::current`] gives the same value from
    /// [`models`](Entity::models).
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // `declares!` makes `protocol::model::DoorBroken` from the model block
    /// // `id = "door-broken"` of the manifest. The real crate writes `mod protocol { ironlark::declares!(); }`.
    ///
    /// // A different mod can show a model on the `door` too. Thus the mod reads the model.
    /// async fn shows_broken(door: Entity) -> Result<bool> {
    ///     let model = door.current_model().await?;
    ///     Ok(model == protocol::model::DoorBroken)
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Refused`](crate::ErrorKind::Refused) for a body that shows no model:
    /// a shape, or the body that the engine supplies.
    ///
    /// [`Gone`](crate::ErrorKind::Gone) for a body that is not in the world.
    ///
    /// # Speed
    ///
    /// One operation in the host. It waits for one frame of the world.
    pub async fn current_model(self) -> Result<ModelId> {
        crate::host::entity::current_model(self).await
    }

    /// All models on this body: the model of the body, and the model that each
    /// mod shows on it, newest first. Each mod can read each body.
    ///
    /// [`BodyModels::current`] gives the model that the body shows. A mod finds
    /// its entry in [`BodyModels::shown`] when it compares
    /// [`shown_by`](ShownModel::shown_by) with [`SourceId::own`]. The models
    /// that are applicable to the body have the
    /// [`rig_spec`](crate::Model::rig_spec) of [`own`](BodyModels::own).
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // `Entity`, `SourceId`, `ShownModel` and `Result` come from the `prelude`.
    /// // The entry of this mod on the `door`, if there is one. A mod removes it with `remove`.
    /// async fn entry_of_this_mod(door: Entity) -> Result<Option<ShownModel>> {
    ///     let this_mod = SourceId::own()?;
    ///     let on_door = door.models().await?;
    ///     Ok(on_door.shown.into_iter().find(|shown| shown.shown_by == this_mod))
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Refused`](crate::ErrorKind::Refused) for a body that shows no model:
    /// a shape, or the body that the engine supplies.
    ///
    /// [`Gone`](crate::ErrorKind::Gone) for a body that is not in the world.
    ///
    /// # Speed
    ///
    /// One operation in the host. It waits for one frame of the world. The
    /// list has one entry for each mod that shows a model on the body.
    pub async fn models(self) -> Result<BodyModels> {
        crate::host::entity::models(self).await
    }
}

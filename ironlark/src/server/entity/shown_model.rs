//! One model that one mod shows on one body.

use super::Entity;
use crate::error::Result;
use crate::ids::{ModelId, SourceId};

/// One model that one mod shows on one body.
///
/// [`Entity::show_model`] gives the entry that it makes, and
/// [`BodyModels::shown`](crate::server::BodyModels::shown) lists the entries
/// of all mods on a body. A body keeps one entry for each mod. Thus a mod
/// finds its entry when it compares [`shown_by`](ShownModel::shown_by) with
/// [`SourceId::own`].
///
/// Each mod can read the entries of all mods. Only the mod in `shown_by` can
/// remove an entry, with [`withdraw`](ShownModel::withdraw).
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
///
/// // The mod keeps the entry, and removes it to repair the door.
/// async fn repair_door(broken: ShownModel) -> Result<()> {
///     broken.withdraw().await
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownModel {
    /// The body that shows the model.
    pub body: Entity,
    /// The model that the body shows.
    pub model: ModelId,
    /// The mod that shows the model.
    pub shown_by: SourceId,
}

impl ShownModel {
    /// Removes this entry from its body, for all players.
    ///
    /// Then the body shows the newest model of a different mod. If no mod
    /// shows a model on it, the body shows the model of its spawn, or the
    /// model of its archetype. The model of the spawn stays on the body.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // `declares!` makes `protocol::model::DoorBroken` from the model block
    /// // `id = "door-broken"` of the manifest. The real crate writes `mod protocol { ironlark::declares!(); }`.
    ///
    /// // The door shows the broken model. Then the mod removes it to repair the door.
    /// async fn break_and_repair(door: Entity) {
    ///     let broken = match door.show_model(protocol::model::DoorBroken).await {
    ///         Ok(broken) => broken,
    ///         Err(e) => {
    ///             log::warn!("the door did not show the broken model: {e}");
    ///             return;
    ///         }
    ///     };
    ///     if let Err(e) = broken.withdraw().await {
    ///         log::warn!("the door kept the broken model: {e}");
    ///     }
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Refused`](crate::ErrorKind::Refused) when `shown_by` is not this mod.
    /// The entry stays on the body.
    ///
    /// [`Gone`](crate::ErrorKind::Gone) when the entry is not on the body. Thus
    /// this mod removed it, or this mod showed a different model on the body
    /// after it. The newer model stays. [`Gone`](crate::ErrorKind::Gone) also
    /// for a body that is not in the world.
    ///
    /// # Speed
    ///
    /// One operation in the host. It waits for one frame of the world.
    pub async fn withdraw(self) -> Result<()> {
        crate::host::entity::withdraw_model(self.body, self.shown_by, self.model).await
    }
}

//! What a show of a model takes: the item a model block mints, or an id.

use crate::error::Result;
use crate::ids::ModelId;

/// What [`Entity::show_model`](crate::Entity::show_model) takes as its
/// model: the item `declares!` mints from a model block, or a [`ModelId`] from
/// [`resolve::model`](crate::server::resolve::model), never a bare string.
///
/// The minted item resolves its own name once, on its first use. A model
/// block with `id = "door-broken"` mints `model::DoorBroken`, whatever else
/// the block names. The item compares equal to the [`ModelId`] it resolves to,
/// so the answer of
/// [`Entity::current_model`](crate::Entity::current_model) is checked
/// against it directly.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `protocol` is `ironlark::declares!("../mod.toml")` for a manifest with this
/// // model block:
/// //
/// // `[[declares.model]]`
/// // `id = "door-broken"`
/// // `file.path = "door-broken.glb"`
/// //
/// // It makes `model::DoorBroken`. `Entity`, `ShownModel` and `Result` come from
/// // the `prelude`.
/// async fn break_down(door: &Entity) -> Result<ShownModel> {
///     door.show_model(protocol::model::DoorBroken).await
/// }
///
/// async fn is_broken(door: &Entity) -> Result<bool> {
///     door.current_model()
///         .await
///         .map(|shown| shown == protocol::model::DoorBroken)
/// }
/// ```
///
/// # What refuses
///
/// The trait only says which of the two forms the caller holds. A name no
/// model block declares refuses at the resolve or at the first show, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared).
pub trait ShowableModel: Copy {
    /// Which of the two it is. Generated, not written by hand.
    #[doc(hidden)]
    fn source(self) -> ModelSource;
}

/// How a [`ShowableModel`] reaches its id. Not a surface an author names.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum ModelSource {
    /// Already resolved.
    Ready(ModelId),
    /// Resolved on first use, behind the item's own cell.
    Lazy(fn() -> Result<ModelId>),
}

impl ModelSource {
    /// The id, resolving it now if the item has not yet.
    pub(crate) fn id(self) -> Result<ModelId> {
        match self {
            Self::Ready(id) => Ok(id),
            Self::Lazy(resolve) => resolve(),
        }
    }
}

impl ShowableModel for ModelId {
    fn source(self) -> ModelSource {
        ModelSource::Ready(self)
    }
}

#[doc(hidden)]
pub fn resolve_model_once(
    cell: &crate::State<Option<ModelId>>,
    name: &'static str,
) -> Result<ModelId> {
    crate::protocol::resolved::resolve_once(cell, || crate::shared::resolve::model(name))
}

/// Whether `model` resolves to `id`; a name that resolves to nothing is no id.
#[doc(hidden)]
pub fn is_model(model: impl ShowableModel, id: ModelId) -> bool {
    model.source().id().is_ok_and(|resolved| resolved == id)
}

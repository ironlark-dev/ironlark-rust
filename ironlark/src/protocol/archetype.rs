//! What a spawn takes as its archetype: the item an archetype block mints, or an id.

use crate::error::Result;
use crate::ids::ArchetypeId;

/// What [`Entity::spawn`](crate::Entity::spawn) takes as its
/// archetype: the item `declares!` mints from an archetype block, or an
/// [`ArchetypeId`] from
/// [`resolve::archetype`](crate::server::resolve::archetype), never a bare
/// string.
///
/// The minted item resolves its own name once, on its first spawn. An
/// archetype block with `id = "door"` mints `archetype::Door`, whatever else
/// the block names. Another mod's archetype has no item in this crate, so it
/// is resolved by its full name and spawned by the id that answers.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `protocol` is `ironlark::declares!("../mod.toml")` for a manifest with this
/// // archetype block:
/// //
/// // `[[declares.archetype]]`
/// // `id = "door"`
/// // `model = "door"`
/// //
/// // It makes `archetype::Door`. `Entity`, `SpawnPoint`, `ArchetypeId` and
/// // `Result` come from the `prelude`.
/// async fn hang(at: SpawnPoint) -> Result<Entity> {
///     Entity::spawn(protocol::archetype::Door, at).await
/// }
///
/// async fn drop_a_crate(crate_id: ArchetypeId, at: SpawnPoint) -> Result<Entity> {
///     Entity::spawn(crate_id, at).await
/// }
/// ```
///
/// # What refuses
///
/// The trait only says which of the two forms the caller holds. A name no
/// archetype block declares refuses at the resolve or at the first spawn, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared).
pub trait SpawnableArchetype: Copy {
    /// Which of the two it is. Generated, not written by hand.
    #[doc(hidden)]
    fn source(self) -> ArchetypeSource;
}

/// How a [`SpawnableArchetype`] reaches its id. Not a surface an author names.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum ArchetypeSource {
    /// Already resolved.
    Ready(ArchetypeId),
    /// Resolved on first use, behind the item's own cell.
    Lazy(fn() -> Result<ArchetypeId>),
}

impl ArchetypeSource {
    /// The id, resolving it now if the item has not yet.
    pub(crate) fn id(self) -> Result<ArchetypeId> {
        match self {
            Self::Ready(id) => Ok(id),
            Self::Lazy(resolve) => resolve(),
        }
    }
}

impl SpawnableArchetype for ArchetypeId {
    fn source(self) -> ArchetypeSource {
        ArchetypeSource::Ready(self)
    }
}

#[doc(hidden)]
pub fn resolve_archetype_once(
    cell: &crate::State<Option<ArchetypeId>>,
    name: &'static str,
) -> Result<ArchetypeId> {
    crate::protocol::resolved::resolve_once(cell, || crate::shared::resolve::archetype(name))
}

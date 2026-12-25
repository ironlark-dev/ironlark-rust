//! The `id` of an entity: the text that its owner gives it.

use super::Entity;
use crate::error::Result;

impl Entity {
    /// Gives this entity its one `id`.
    ///
    /// Only the owner of the entity can give it an `id`. The owner is the mod that did the
    /// spawn of the entity. If no mod did the spawn, the owner is the mod that declares the
    /// archetype. The full `id` has the name of the owner. Thus `door/north` from the mod
    /// `author:doors` becomes `author:doors/entity/door/north`. Each mod can read the full
    /// `id` with [`id`](Entity::id).
    /// [`world::entity_by_id`](crate::server::world::entity_by_id) and
    /// [`world::find_entities`](crate::server::world::find_entities) find the entity by
    /// that text.
    ///
    /// A second `set_id` replaces the `id`. [`Spawn::id`](super::Spawn::id) gives the `id`
    /// from the first tick of the entity.
    ///
    /// An `id` does not change the mod that the hooks of the entity go to. They go to the
    /// mod that declares the archetype, and they give the entity by its number.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // The door mod moves its north door to the south wall, and changes its `id`.
    /// async fn move_to_the_south_wall(door: Entity) -> Result<()> {
    ///     door.set_translation(Vec3::new(0.0, 0.0, -4.0)).await?;
    ///     door.set_id("door/south").await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// - [`Refused`](crate::ErrorKind::Refused) when this mod is not the owner. The message
    ///   gives the name of the owner.
    /// - [`Refused`](crate::ErrorKind::Refused) when a different entity has the full `id`,
    ///   or when the `id` does not have the correct form. The form is names with `/` or `:`
    ///   between them. A name has the letters `a` to `z`, the numbers `0` to `9`, and one
    ///   `-` between two words.
    /// - [`Gone`](crate::ErrorKind::Gone) when the entity is not in the world.
    pub async fn set_id(self, id: &str) -> Result<()> {
        crate::host::entity::set_id(self, id).await
    }

    /// The full `id` that the owner gave this entity, or `None` when the owner gave it no
    /// `id`.
    ///
    /// The text is `<mod>/entity/<id>`: the name of the owner mod, and the `id` that the
    /// owner gave with [`set_id`](Entity::set_id). Each mod can read the `id` of each
    /// entity. [`world::entity_by_id`](crate::server::world::entity_by_id) finds the entity
    /// with the same text.
    ///
    /// The function goes into the world, thus the result comes at a subsequent frame.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A light mod writes in the log which door opened, by its `id` when the door has one.
    /// async fn log_the_open_door(door: Entity) {
    ///     match door.id().await {
    ///         Ok(Some(id)) => log::info!("{id} opened"),
    ///         Ok(None) => log::info!("a door with no id opened"),
    ///         Err(e) => log::warn!("the door is not in the world: {e}"),
    ///     }
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Gone`](crate::ErrorKind::Gone) when the entity is not in the world.
    pub async fn id(self) -> Result<Option<String>> {
        crate::host::entity::id(self).await
    }
}

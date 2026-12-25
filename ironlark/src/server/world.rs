//! The entities in the world, as the server half finds them and moves their states.
//!
//! Each function finds or moves many entities. A function on one [`Entity`] is
//! a method of that entity.
//!
//! ```
//! use ironlark::server::prelude::*;
//!
//! // A light mod counts the doors of the door mod `author:doors`. `world` comes
//! // from the `prelude` import above.
//! fn door_count() -> Result<usize> {
//!     Ok(world::find_entities("author:doors/entity/door")?.len())
//! }
//! ```

use crate::Entity;
use crate::error::Result;

pub use crate::entity_states::verbs::{
    enter_state_of_each, entities_in_states, entities_in_states_of,
};

/// The entity with this full `id`, of this mod or of a different mod.
///
/// The full `id` is the text that [`id`](Entity::id) gives. It is the name of the owner
/// mod, then `/entity/`, then the `id` that the owner gave with
/// [`set_id`](Entity::set_id). The host finds the text in its index, and does not wait
/// for the world. Thus the function has no `await`.
///
/// This function is not necessary for a mod that keeps the [`Entity`] from
/// [`spawn`](Entity::spawn). The number of an entity is a value that the mod can keep.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // A light mod finds the north door of the door mod `author:doors`. The door mod
/// // gave the door the `id` "door/north" with `Entity::set_id`.
/// fn north_door() -> Option<Entity> {
///     match world::entity_by_id("author:doors/entity/door/north") {
///         Ok(door) => door,
///         Err(e) => {
///             log::warn!("the entities cannot be found: {e}");
///             None
///         }
///     }
/// }
/// ```
///
/// # Errors
///
/// `Ok(None)` when no entity has the `id`. This is not an error. In a session, no other
/// result occurs. In a `cargo test`, there is no world, and the function gives
/// [`Other`](crate::ErrorKind::Other).
pub fn entity_by_id(id: &str) -> Result<Option<Entity>> {
    crate::host::entity::by_id(id)
}

/// The entity with this full `id`, and each entity below it.
///
/// The signs `/` and `:` are the limits of a name. Thus `author:doors/entity/door`
/// finds `author:doors/entity/door`, `author:doors/entity/door/north` and
/// `author:doors/entity/door:7`. It does not find `author:doors/entity/door-2`. The
/// full name of a mod, `author:doors`, finds each entity that the mod gave an `id`.
///
/// The entities come in the sequence of their full `id`. The host gives them in pages
/// of 256, and the SDK reads all pages. Thus the list has each entity, and its length
/// has no limit. Each page is one function of the host, with no wait for the world.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // A light mod makes all doors of the door mod `author:doors` red. The door mod gave
/// // each door an `id` below "door", for example "door/north".
/// async fn redden_the_doors() {
///     let doors = match world::find_entities("author:doors/entity/door") {
///         Ok(doors) => doors,
///         Err(e) => {
///             log::error!("the doors cannot be found: {e}");
///             return;
///         }
///     };
///     let red = Rgba { r: 1.0, g: 0.2, b: 0.2, a: 1.0 };
///     for door in doors {
///         if let Err(e) = door.set_base_color(red).await {
///             log::warn!("a door did not become red: {e}");
///         }
///     }
/// }
/// ```
///
/// # Errors
///
/// An empty list when no entity has the `id`. This is not an error. In a `cargo test`,
/// there is no world, and the function gives [`Other`](crate::ErrorKind::Other).
pub fn find_entities(id: &str) -> Result<Vec<Entity>> {
    crate::host::entity::find(id)
}

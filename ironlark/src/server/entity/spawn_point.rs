#[cfg(doc)]
use super::Entity;
use crate::math::Vec3;

/// A place something may appear and which way it faces: a world-space position
/// in metres, and a yaw about the up axis in radians.
///
/// One type covers both directions. [`Entity::spawn`] takes it as where to put
/// a new instance, and
/// [`map::spawn_points`](crate::server::map::spawn_points) answers with the
/// ones the loaded map suggests, so a point read from the map feeds straight
/// into a spawn with nothing to convert.
///
/// The host writes exactly these two onto the instance. There is no ground
/// snap, no collision resolve and no nudge, because placement belongs to the
/// mod that asked for it. A `y` under the floor puts the instance under the
/// floor. A mod that owns one fixed spot hard-codes it. A mod that must stand
/// something on terrain it did not author computes the spot instead, casting a
/// ray straight down and reading the ground height out of the
/// [`RayHit`](crate::server::spatial::RayHit) that comes back.
///
/// `yaw` turns the instance about the up axis and nothing else. There is no
/// pitch and no roll here. Zero is the archetype's authored direction.
/// [`map::spawn_points`](crate::server::map::spawn_points) answers in radians
/// too, so one of the map's suggested points feeds straight back into a spawn.
///
/// Server realm, because spawning is. A client mod renders what the session
/// tells it about and creates nothing of its own.
///
/// Nothing in this struct is refused. Every value is legal, one that puts the
/// instance inside a wall among them, and the transform is applied as handed
/// over. What a spawn refuses on is the archetype and the model it is spawned
/// in, and that is [`Entity::spawn`]'s subject.
///
/// The example places one instance of an archetype this mod declares and gives
/// it an id. [`Entity::set_id`] is what puts that id into the events the
/// instance raises, so it is worth the second call.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
///
/// // `SpawnPoint`, `Vec3` and `Entity` come from the `prelude` above. `door` is an
/// // archetype of this mod. The `mod.toml` file adjacent to the package declares it,
/// // adjacent to the model that it shows:
/// //
/// // `[[declares.model]]`
/// // `id = "door"`
/// // `file.path = "door.glb"`
/// //
/// // `[[declares.archetype]]`
/// // `id = "door"`
/// // `model = "door"`
/// //
/// // `ironlark::declares!("../mod.toml")` reads that block and makes
/// // `archetype::Door` from the `id`. Thus the compiler examines the name here,
/// // and not the session.
/// async fn hang_a_door() {
///     let at = SpawnPoint {
///         position: Vec3::new(-4.0, 0.0, 4.0),
///         yaw: 0.0,
///     };
///     match Entity::spawn(protocol::archetype::Door, at).await {
///         Ok(door) => {
///             if let Err(e) = door.set_id("door/north").await {
///                 log::error!("the door is unreachable by id: {e}");
///             }
///         }
///         Err(e) => log::error!("no door this session: {e}"),
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpawnPoint {
    /// Where it lands.
    pub position: Vec3,
    /// Which way it faces, in radians.
    pub yaw: f32,
}

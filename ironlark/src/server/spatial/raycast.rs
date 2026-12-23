use core::future::IntoFuture;

use super::exclude::Exclude;
use crate::HostOperation;
use crate::error::Result;
use crate::math::Vec3;
use crate::server::entity::Entity;
use crate::server::events::PhysicsObject;

/// Everything [`raycast`] reports about the first surface a ray met.
///
/// This is how a mod reads the world instead of assuming it. Two shapes cover
/// most of the uses.
///
/// A mod stands a prop on terrain it did not author by casting straight down
/// over the spot it is considering and taking
/// [`position`](RayHit::position)`.y` as the ground height there. Finding no
/// hit at all is how it learns the map's colliders do not exist yet, so it
/// returns and probes again on the next tick rather than leaving the prop in
/// the air.
///
/// A mod asks whether one point can see a player by casting toward them,
/// with the caster's own body in [`Raycast::exclude`]. The line is clear when
/// [`object`](RayHit::object) is that player's
/// [`PhysicsObject::Player`], and anything else
/// struck first is cover.
///
/// Server realm, like [`raycast`] itself, because the world the ray travels
/// through is the server's.
///
/// # What always arrives, and what does not
///
/// [`position`](RayHit::position), [`normal`](RayHit::normal) and
/// [`distance`](RayHit::distance) are always there. `position` is the origin
/// advanced by `distance` along the direction, and `normal` is the surface
/// normal at that point.
///
/// [`object`](RayHit::object) is always there too. It names what was struck as
/// a [`PhysicsObject`]: a player and the body they control, any other
/// entity whichever mod owns it, or the map. [`Entity::id`] answers the id the
/// owner of a struck entity gave it.
///
/// # What refuses
///
/// The cast answers with a hit, with nothing, or with the refusal
/// [`raycast`] lists, so a clear line reads apart from a host that could not
/// answer.
///
/// # Example
///
/// Probing the ground under a spot. The server prelude mints
/// [`Vec3`] and the [`spatial`](crate::server::spatial) module
/// the verb lives in.
///
/// ```
/// // This line imports `Vec3`, `Rgba` and `spatial`.
/// use ironlark::server::prelude::*;
///
/// /// The height of the ground of the map at `(x, z)`, found from above.
/// async fn ground_height(x: f32, z: f32, from_y: f32, fallback: f32) -> f32 {
///     // Start high above the point. Thus the `raycast` does not start in the ground.
///     let origin = Vec3::new(x, from_y + 20.0, z);
///     // Straight down. The length is not important, because the host changes it to 1.
///     let down = Vec3::new(0.0, -1.0, 0.0);
///     // The third value is the maximum distance of the `raycast`: 100 m.
///     match spatial::raycast(origin, down, 100.0).exclude_every_entity().await {
///         Ok(Some(hit)) => hit.position.y,
///         // The point is not on the map, or the host did not load the map shapes at this time, or it gave an error.
///         Ok(None) | Err(_) => fallback,
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    /// What the ray struck first: a player's body, any other entity
    /// whichever mod owns it, or the map.
    pub object: PhysicsObject,
    /// Where the ray met the surface, in world space. The origin advanced by
    /// [`distance`](RayHit::distance) along the direction cast.
    pub position: Vec3,
    /// The surface normal at [`position`](RayHit::position).
    pub normal: Vec3,
    /// Metres from the ray's origin to [`position`](RayHit::position).
    pub distance: f32,
}

/// Casts a ray through the world and answers with the closest thing it meets.
///
/// Travels from `origin` along `direction` for at most `max_distance` metres
/// and reports the FIRST surface, not a list. This is the verb a mod reaches
/// for when it has to place something on ground it did not author, or decide
/// whether one point can see another. Casting straight down over a spot gives
/// the ground height there. Casting from one point toward a thing, and reading
/// whether [`object`](RayHit::object) is that thing, says whether anything
/// stands in the way.
///
/// `origin` is a place in the world and `direction` is a direction through it,
/// both [`Vec3`]. The host normalizes the direction, so its length is free.
/// `max_distance` is in metres. [`Raycast::exclude`] names entities the ray
/// passes through, so a mod casting from inside its own body names that body
/// there, and [`Raycast::exclude_every_entity`] passes through every entity, so
/// the ray strikes the map alone. It reaches this crate through
/// [`server::spatial`](crate::server::spatial), which the server prelude
/// carries. See [`RayHit`] for the shape of an answer and an example of the
/// downward probe.
///
/// Server realm, because the world the ray travels through is the server's. A
/// client half has nothing authoritative to cast against.
///
/// # What the ray can see
///
/// Map geometry, and the collision shapes of instances whose archetype
/// declares `interact` or `contact` in its `mod.toml` entry. Everything else
/// in the world is invisible to it. An archetype that declares neither carries
/// no collision shape at all, and a pass-through zone declared `solid = false`
/// that is not also interactable is deliberately transparent, so a trigger
/// volume never swallows a cast aimed through it.
///
/// A player's body is struck like anything else, and reported as
/// [`PhysicsObject::Player`].
///
/// A hit always carries where, how far and what, whichever mod owns what it
/// struck. See [`RayHit`].
///
/// # Example
///
/// Standing a prop on ground this mod did not author: cast straight down from
/// above the spot and read the height out of the hit.
///
/// ```
/// // This line imports `Vec3`, `Entity`, `SpawnPoint` and `spatial`.
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
///
/// // `ironlark::declares!("../mod.toml")` makes `archetype::Door` from the
/// // `[[declares.archetype]]` block of this mod.
/// async fn stand_a_door_at(x: f32, z: f32) {
///     let from = Vec3::new(x, 50.0, z);
///     let down = Vec3::new(0.0, -1.0, 0.0);
///     let Ok(Some(hit)) = spatial::raycast(from, down, 100.0).exclude_every_entity().await else {
///         log::warn!("nothing under ({x}, {z}) within 100 metres");
///         return;
///     };
///     let at = SpawnPoint { position: hit.position, yaw: 0.0 };
///     if let Err(e) = Entity::spawn(protocol::archetype::Door, at).await {
///         log::error!("no door this session: {e}");
///     }
/// }
/// ```
///
/// # What refuses
///
/// A list of more than 1024 entities to leave out answers
/// [`TooLarge`](crate::ErrorKind::TooLarge), and a host that could not answer
/// within its reply window answers [`Other`](crate::ErrorKind::Other).
///
/// A ray that meets nothing, a direction of zero length and a direction that is
/// not finite all answer `Ok(None)`, and the host writes no line for any of
/// them. Check a computed direction before casting along it.
///
/// Each call is one crossing into the host and back, so the cost of a scan is
/// the number of casts it makes rather than the arithmetic around them. On the
/// build machine there is no world, so every cast answers `Ok(None)` and a test
/// written against a hit has to supply one itself.
pub fn raycast(
    origin: Vec3,
    direction: Vec3,
    max_distance: f32,
) -> Raycast<'static, impl HostOperation<RaycastInput, Output = Result<Option<RayHit>>> + Copy> {
    Raycast {
        origin,
        direction,
        max_distance,
        exclude: Exclude::Entities(&[]),
        operation: crate::host::spatial::raycast,
    }
}

/// A ray [`raycast`] built, in the server realm: [`exclude`](Self::exclude) names entities it
/// passes through, such as the caster's own body, [`exclude_every_entity`](Self::exclude_every_entity)
/// lets it strike the map alone, and awaiting it casts and answers what [`raycast`] lists.
/// ```
/// # use ironlark::server::prelude::*; let (eye, toward, me) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Entity::new(1));
/// let sight = spatial::raycast(eye, toward, 20.0).exclude(&[me]); // `.await` casts it
/// ```
#[must_use = "a ray is cast when awaited"]
#[derive(Clone, Copy)]
pub struct Raycast<'a, Op> {
    origin: Vec3,
    direction: Vec3,
    max_distance: f32,
    exclude: Exclude<'a>,
    operation: Op,
}

#[doc(hidden)]
// The test host does not read the fields.
#[allow(dead_code)]
pub struct RaycastInput {
    pub(crate) origin: Vec3,
    pub(crate) direction: Vec3,
    pub(crate) max_distance: f32,
    pub(crate) exclude: crate::host::spatial::Excluded,
}

impl<Op> Raycast<'_, Op> {
    /// The entities the ray passes through, such as the caster's own body.
    ///
    /// At most 1024; a longer list is refused when the ray is awaited.
    pub fn exclude(self, entities: &[Entity]) -> Raycast<'_, Op> {
        Raycast {
            origin: self.origin,
            direction: self.direction,
            max_distance: self.max_distance,
            exclude: Exclude::Entities(entities),
            operation: self.operation,
        }
    }

    /// Passes through every entity, so the ray strikes the map alone.
    pub fn exclude_every_entity(self) -> Self {
        Self {
            exclude: Exclude::EveryEntity,
            ..self
        }
    }
}

impl<Op: HostOperation<RaycastInput>> IntoFuture for Raycast<'_, Op> {
    type Output = Op::Output;
    type IntoFuture = Op::Future;

    fn into_future(self) -> Op::Future {
        self.operation.start(RaycastInput {
            origin: self.origin,
            direction: self.direction,
            max_distance: self.max_distance,
            exclude: crate::host::spatial::excluded(self.exclude),
        })
    }
}

#[cfg(test)]
impl<'a, Op> Raycast<'a, Op> {
    pub(crate) fn with_operation<O>(self, operation: O) -> Raycast<'a, O> {
        Raycast {
            origin: self.origin,
            direction: self.direction,
            max_distance: self.max_distance,
            exclude: self.exclude,
            operation,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::counted_alloc::{record_then_answer, run_counted};
    use crate::math::Vec3;

    fn sent<Op>(query: Raycast<'_, Op>) -> Option<RaycastInput> {
        let slot = RefCell::new(None);
        let query = query.with_operation(|input| record_then_answer(&slot, input, 7));
        run_counted(|| query.into_future());
        slot.take()
    }

    #[test]
    fn a_raycast_gives_each_input_to_the_host_function_in_its_place() {
        let origin = Vec3::new(1.0, 2.0, 3.0);
        let direction = Vec3::new(4.0, 5.0, 6.0);
        let near = [Entity::new(8), Entity::new(9)];
        let ray = || raycast(origin, direction, 7.0);
        let cases = [
            (sent(ray()), Some(Vec::new())),
            (sent(ray().exclude(&near)), Some(near.to_vec())),
            (sent(ray().exclude_every_entity()), None),
        ];
        for (input, excluded) in cases {
            let Some(input) = input else {
                panic!("the host function got no input");
            };
            assert_eq!(input.origin, origin);
            assert_eq!(input.direction, direction);
            assert_eq!(input.max_distance.to_bits(), 7.0_f32.to_bits());
            assert!(input.exclude == excluded);
        }
    }
}

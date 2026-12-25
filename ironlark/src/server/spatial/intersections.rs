use core::future::IntoFuture;

use super::exclude::Exclude;
#[cfg(doc)]
use super::raycast::raycast;
use crate::HostOperation;
use crate::error::Result;
use crate::math::{Quat, Vec3};
use crate::server::entity::Entity;
use crate::server::events::PhysicsObject;
use crate::server::shape::Shape;

/// Gives each item in the world that a shape touches.
///
/// The shape is a [`Shape`] at `at`, turned by `rotation`. The result has one
/// [`PhysicsObject`] for each item that the shape touches. An item is a player
/// with its body, an entity of a mod, or the map.
/// [`Intersections::exclude`] removes entities from the result, and
/// [`Intersections::exclude_every_entity`] removes all entities.
///
/// The shape must touch an item, it does not have to contain it. An item that
/// the shape touches only at an edge is in the result. For example, a player
/// on the edge of an area is in the area.
///
/// This function is in [`server::spatial`](crate::server::spatial), and
/// `server::prelude` contains it. Only the server half has it, the same as
/// [`raycast`].
///
/// # The items in the result
///
/// Each entity in the result is an [`Entity`], and each function of
/// [`Entity`] can use it. Each mod can read the world. The rules of
/// [`Entity::set_component`] tell which changes a mod can make to an item.
///
/// # Example
///
/// An area that finds each player in it at this tick.
///
/// ```
/// // This line imports `Shape`, `PhysicsObject`, `Quat`, `Vec3` and `spatial`.
/// use ironlark::server::prelude::*;
///
/// async fn players_in_the_area(centre: Vec3) {
///     let area = Shape::Sphere(8.0);
///     let Ok(found) = spatial::intersections(area, centre, Quat::IDENTITY).await else {
///         return;
///     };
///     for object in found {
///         match object {
///             PhysicsObject::Player { player, .. } => log::info!("{player} is in the area"),
///             // All other entities, and the map.
///             PhysicsObject::Entity(_) | PhysicsObject::MapGeometry => {}
///             // The list of values can become larger. Thus a `match` on it must have this arm.
///             _ => {}
///         }
///     }
/// }
/// ```
///
/// # Errors and the limit of the result
///
/// It gives the errors of [`raycast`], for the same causes. Thus an empty list
/// tells that no item is in the shape.
///
/// The list has 1024 items at most. At that limit the function stops, and the
/// result does not tell it. Thus a list at the limit is possibly not full.
///
/// An archetype with no `interact` and no `contact` has no collider. Thus no
/// shape can touch it. This is a limit of the world, not of this function.
///
/// Out of the engine there is no world, thus the result is an empty list.
pub fn intersections(
    shape: Shape,
    at: Vec3,
    rotation: Quat,
) -> Intersections<
    'static,
    impl HostOperation<IntersectionsInput, Output = Result<Vec<PhysicsObject>>> + Copy,
> {
    Intersections {
        shape,
        at,
        rotation,
        exclude: Exclude::Entities(&[]),
        operation: crate::host::spatial::intersections,
    }
}

/// The operation that [`intersections`] makes, for the server half.
/// [`exclude`](Self::exclude) removes entities from the result, and
/// [`exclude_every_entity`](Self::exclude_every_entity) removes all entities, thus
/// only the map stays. With `.await`, it gives the result of [`intersections`].
/// ```
/// # use ironlark::server::prelude::*; let (at, me) = (Vec3::new(0.0, 0.0, 0.0), Entity::new(1));
/// let near = spatial::intersections(Shape::Sphere(4.0), at, Quat::IDENTITY).exclude(&[me]);
/// ```
#[must_use = "the operation starts with `.await`"]
#[derive(Clone, Copy)]
pub struct Intersections<'a, Op> {
    shape: Shape,
    at: Vec3,
    rotation: Quat,
    exclude: Exclude<'a>,
    operation: Op,
}

#[doc(hidden)]
// The test host does not read the fields.
#[allow(dead_code)]
pub struct IntersectionsInput {
    pub(crate) shape: Shape,
    pub(crate) at: Vec3,
    pub(crate) rotation: Quat,
    pub(crate) exclude: crate::host::spatial::Excluded,
}

impl<Op> Intersections<'_, Op> {
    /// The entities that the result does not contain.
    ///
    /// A maximum of 1024. A longer list gets an error at the `.await`.
    pub fn exclude(self, entities: &[Entity]) -> Intersections<'_, Op> {
        Intersections {
            shape: self.shape,
            at: self.at,
            rotation: self.rotation,
            exclude: Exclude::Entities(entities),
            operation: self.operation,
        }
    }

    /// Removes all entities from the result, thus only the map stays.
    pub fn exclude_every_entity(self) -> Self {
        Self {
            exclude: Exclude::EveryEntity,
            ..self
        }
    }
}

impl<Op: HostOperation<IntersectionsInput>> IntoFuture for Intersections<'_, Op> {
    type Output = Op::Output;
    type IntoFuture = Op::Future;

    fn into_future(self) -> Op::Future {
        self.operation.start(IntersectionsInput {
            shape: self.shape,
            at: self.at,
            rotation: self.rotation,
            exclude: crate::host::spatial::excluded(self.exclude),
        })
    }
}

#[cfg(test)]
impl<'a, Op> Intersections<'a, Op> {
    pub(crate) fn with_operation<O>(self, operation: O) -> Intersections<'a, O> {
        Intersections {
            shape: self.shape,
            at: self.at,
            rotation: self.rotation,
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
    use crate::math::{Quat, Vec3};
    use crate::server::shape::Shape;

    fn sent<Op>(query: Intersections<'_, Op>) -> Option<IntersectionsInput> {
        let slot = RefCell::new(None);
        let query = query.with_operation(|input| record_then_answer(&slot, input, 7));
        run_counted(|| query.into_future());
        slot.take()
    }

    #[test]
    fn an_intersections_query_gives_each_input_to_the_host_function_in_its_place() {
        let shape = Shape::Capsule(1.0, 2.0);
        let at = Vec3::new(3.0, 4.0, 5.0);
        let rotation = Quat {
            x: 0.0,
            y: 0.6,
            z: 0.0,
            w: 0.8,
        };
        let near = [Entity::new(8), Entity::new(9)];
        let query = || intersections(shape, at, rotation);
        let cases = [
            (sent(query()), Some(Vec::new())),
            (sent(query().exclude(&near)), Some(near.to_vec())),
            (sent(query().exclude_every_entity()), None),
        ];
        for (input, excluded) in cases {
            let Some(input) = input else {
                panic!("the host function got no input");
            };
            assert_eq!(input.shape, shape);
            assert_eq!(input.at, at);
            assert_eq!(input.rotation, rotation);
            assert!(input.exclude == excluded);
        }
    }
}

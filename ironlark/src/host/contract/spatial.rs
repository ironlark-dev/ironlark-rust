use crate::bindings::server::ironlark::host::spatial as host;
use crate::error::Result;
use crate::server::events::PhysicsObject;
use crate::server::shape::Shape;
use crate::server::spatial::{Exclude, IntersectionsInput, RayHit, RaycastInput};

pub(crate) type Excluded = host::Exclude;

pub(crate) fn excluded(exclude: Exclude<'_>) -> Excluded {
    match exclude {
        Exclude::Entities(entities) => {
            host::Exclude::Entities(entities.iter().map(|entity| u64::from(*entity)).collect())
        }
        Exclude::EveryEntity => host::Exclude::EveryEntity,
    }
}

pub(crate) async fn raycast(input: RaycastInput) -> Result<Option<RayHit>> {
    let hit = host::raycast(
        input.origin.into(),
        input.direction.into(),
        input.max_distance,
        input.exclude,
    )
    .await?;
    Ok(hit.map(|hit| RayHit {
        object: hit.object.into(),
        position: hit.position.into(),
        normal: hit.normal.into(),
        distance: hit.distance,
    }))
}

pub(crate) async fn intersections(input: IntersectionsInput) -> Result<Vec<PhysicsObject>> {
    let shape = match input.shape {
        Shape::Box(size) => host::Shape::Box(size.into()),
        Shape::Sphere(radius) => host::Shape::Sphere(radius),
        Shape::Capsule(radius, length) => host::Shape::Capsule((radius, length)),
        Shape::Cylinder(radius, height) => host::Shape::Cylinder((radius, height)),
    };
    let found =
        host::intersections(shape, input.at.into(), input.rotation.into(), input.exclude).await?;
    Ok(found.into_iter().map(PhysicsObject::from).collect())
}

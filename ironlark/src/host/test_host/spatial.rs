use crate::error::Result;
use crate::server::entity::Entity;
use crate::server::events::PhysicsObject;
use crate::server::spatial::{Exclude, IntersectionsInput, RayHit, RaycastInput};

pub(crate) type Excluded = Option<Vec<Entity>>;

pub(crate) fn excluded(exclude: Exclude<'_>) -> Excluded {
    match exclude {
        Exclude::Entities(entities) => Some(entities.to_vec()),
        Exclude::EveryEntity => None,
    }
}

pub(crate) async fn raycast(_input: RaycastInput) -> Result<Option<RayHit>> {
    Ok(None)
}

pub(crate) async fn intersections(_input: IntersectionsInput) -> Result<Vec<PhysicsObject>> {
    Ok(Vec::new())
}

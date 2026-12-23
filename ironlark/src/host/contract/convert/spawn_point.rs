use crate::bindings::server::ironlark::host::{entity, map_api};
use crate::server::entity::SpawnPoint;

impl From<SpawnPoint> for entity::SpawnPoint {
    fn from(at: SpawnPoint) -> Self {
        entity::SpawnPoint {
            position: at.position.into(),
            yaw: at.yaw,
        }
    }
}

impl From<map_api::SpawnPoint> for SpawnPoint {
    fn from(at: map_api::SpawnPoint) -> Self {
        SpawnPoint {
            position: at.position.into(),
            yaw: at.yaw,
        }
    }
}

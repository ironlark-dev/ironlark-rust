use crate::math::Vec3;
use crate::server::entity::SpawnPoint;

pub(crate) async fn spawn_points() -> Vec<SpawnPoint> {
    vec![SpawnPoint {
        position: Vec3::new(0.0, 0.0, 0.0),
        yaw: 0.0,
    }]
}

use crate::bindings::server::ironlark::host::map_api as host;
use crate::server::entity::SpawnPoint;

pub(crate) async fn spawn_points() -> Vec<SpawnPoint> {
    host::spawn_points()
        .await
        .into_iter()
        .map(SpawnPoint::from)
        .collect()
}

use super::convert::player::player;
use crate::bindings::client::ironlark::host::local_player;
use crate::bindings::server::ironlark::host::session as host;
use crate::error::Result;
use crate::ids::SessionId;
use crate::server::entity::Entity;
use crate::shared::user::User;

// `players` makes no new list only while the two `Player` types keep the dimensions of the record.
const _: () = {
    use core::mem::{align_of, size_of};
    assert!(size_of::<host::Player>() == size_of::<crate::server::Player>());
    assert!(align_of::<host::Player>() == align_of::<crate::server::Player>());
    assert!(size_of::<host::Player>() == size_of::<crate::client::Player>());
    assert!(align_of::<host::Player>() == align_of::<crate::client::Player>());
};

pub(crate) async fn players<P>(
    make: impl Fn(SessionId, String, Option<User>) -> P,
) -> Result<Vec<P>> {
    let each = host::players().await?;
    Ok(each
        .into_iter()
        .map(|record| player(record, &make))
        .collect())
}

pub(crate) async fn player_by_session_id<P>(
    session_id: SessionId,
    make: impl FnOnce(SessionId, String, Option<User>) -> P,
) -> Result<P> {
    let record = host::player_by_session_id(session_id.into()).await?;
    Ok(player(record, make))
}

pub(crate) async fn body(player: SessionId) -> Result<Option<Entity>> {
    let body = host::body_of(player.into()).await?;
    Ok(body.map(Entity::new))
}

pub(crate) fn local_player<P>(
    make: impl FnOnce(SessionId, String, Option<User>) -> P,
) -> Option<P> {
    local_player::player().map(|record| player(record, make))
}

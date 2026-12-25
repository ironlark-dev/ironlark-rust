use super::convert::player::player;
use crate::bindings::server::ironlark::host::player as host;
use crate::error::Result;
use crate::ids::{ProfileId, SessionId, UserId};
use crate::server::Player;

pub(crate) async fn player_by_user_id(user_id: UserId) -> Result<Option<Player>> {
    let found = host::player_by_user_id(user_id.into()).await?;
    Ok(found.map(|record| player(record, Player::new)))
}

pub(crate) async fn profile(session: SessionId) -> Result<Option<ProfileId>> {
    let profile = host::profile(session.into()).await?;
    Ok(profile.map(ProfileId::from))
}

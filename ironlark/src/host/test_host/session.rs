use crate::error::Result;
use crate::ids::SessionId;
use crate::server::entity::Entity;
use crate::shared::user::User;
use crate::testing::{FakePlayer, given_local_player, given_player, given_players, gone};

/// The `Player` of a half, made by `make` from the player that a test gave.
pub(super) fn from_fake<P>(
    given: &FakePlayer,
    make: impl FnOnce(SessionId, String, Option<User>) -> P,
) -> P {
    make(given.session_id, given.name.clone(), given.user.clone())
}

pub(crate) async fn players<P>(
    make: impl Fn(SessionId, String, Option<User>) -> P,
) -> Result<Vec<P>> {
    Ok(given_players(|given| Some(from_fake(given, &make))))
}

pub(crate) async fn player_by_session_id<P>(
    session_id: SessionId,
    make: impl FnOnce(SessionId, String, Option<User>) -> P,
) -> Result<P> {
    given_player(session_id, |given| from_fake(given, make)).ok_or_else(|| gone(session_id))
}

pub(crate) async fn body(player: SessionId) -> Result<Option<Entity>> {
    given_player(player, |given| given.body).ok_or_else(|| gone(player))
}

pub(crate) fn local_player<P>(
    make: impl FnOnce(SessionId, String, Option<User>) -> P,
) -> Option<P> {
    let session_id = given_local_player()?;
    given_player(session_id, |given| from_fake(given, make))
}

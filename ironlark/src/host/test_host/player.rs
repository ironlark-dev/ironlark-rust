use super::session::from_fake;
use crate::error::Result;
use crate::ids::{ProfileId, SessionId, UserId};
use crate::server::Player;
use crate::testing::{given_player, given_players, gone};

pub(crate) async fn player_by_user_id(user_id: UserId) -> Result<Option<Player>> {
    let mut found = given_players(|given| {
        let account = given.user.as_ref().map(|user| user.id);
        (account == Some(user_id)).then(|| from_fake(given, Player::new))
    });
    Ok(found.pop())
}

pub(crate) async fn profile(session: SessionId) -> Result<Option<ProfileId>> {
    given_player(session, |player| player.profile).ok_or_else(|| gone(session))
}

//! The players in the session, as the server half reads them.
//!
//! Each function is one operation in the host. A [`Player`] keeps its name
//! and its account, thus a read of a field is not an operation in the host.
//!
//! ```
//! use ironlark::server::prelude::*;
//!
//! // The name of each player in the session. `session` comes from the
//! // `prelude` import above.
//! async fn names() -> Result<Vec<String>> {
//!     Ok(session::players().await?.into_iter().map(|player| player.name).collect())
//! }
//! ```

use super::Player;
use crate::error::Result;
use crate::ids::{SessionId, UserId};

/// Each player who is in the session at this time, in the sequence of the
/// session numbers.
///
/// One operation in the host gives the full list. A player can come or go
/// after the mod gets the list. A mod that starts in a session with players
/// uses this function, because it did not get their
/// [`on_join`](crate::server::hooks).
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `SessionId` and `session` come from the `prelude` import above.
/// ironlark::state! {
///     static TEAM: Vec<SessionId> = Vec::new();
/// }
///
/// ironlark::server::hooks!(init);
///
/// async fn init() {
///     // The mod starts in a session that has players. It puts each one in the team.
///     match session::players().await {
///         Ok(players) => TEAM.set(players.iter().map(|player| player.session_id).collect()),
///         Err(e) => log::warn!("the players are not available: {e}"),
///     }
/// }
/// ```
///
/// # Errors
///
/// [`Other`](crate::ErrorKind::Other) when the host cannot read the session.
pub async fn players() -> Result<Vec<Player>> {
    crate::host::session::players(Player::new).await
}

/// The player with the number `session_id`.
///
/// A message and a [`State`](crate::State) value keep a [`SessionId`]. This
/// function gives the `Player` again. It is one operation in the host.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // A race keeps the number of the player who is first. `SessionId` and
/// // `session` come from the `prelude` import above.
/// async fn name_of_the_winner(first: SessionId) -> Result<String> {
///     Ok(session::player_by_session_id(first).await?.name)
/// }
/// ```
///
/// # Errors
///
/// - [`Gone`](crate::ErrorKind::Gone) when no player in the session has the
///   number `session_id`, for example after the player went out.
/// - [`Other`](crate::ErrorKind::Other) when the host cannot read the session.
pub async fn player_by_session_id(session_id: SessionId) -> Result<Player> {
    crate::host::session::player_by_session_id(session_id, Player::new).await
}

/// The player who has the account `user_id`, or `None` when no player in the
/// session has that account.
///
/// A player with no account is not found with this function. It is one
/// operation in the host.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // A mod keeps the accounts of the friends of a player. `UserId` and `session`
/// // come from the `prelude` import above.
/// async fn is_in_the_session(friend: UserId) -> Result<bool> {
///     Ok(session::player_by_user_id(friend).await?.is_some())
/// }
/// ```
///
/// # Errors
///
/// [`Other`](crate::ErrorKind::Other) when the host cannot read the session.
pub async fn player_by_user_id(user_id: UserId) -> Result<Option<Player>> {
    super::player::player_by_user_id(user_id).await
}

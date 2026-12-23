//! The players in the session, as the client half reads them.
//!
//! Each function is one operation in the host. A [`Player`] keeps its name
//! and its account, thus a read of a field is not an operation in the host.
//!
//! ```
//! use ironlark::client::prelude::*;
//!
//! // A lobby shows how many players wait. `Result` and `session` come from the
//! // `prelude` import above.
//! async fn waiting() -> Result<usize> {
//!     Ok(session::players().await?.len())
//! }
//! ```

use super::Player;
use crate::error::Result;
use crate::ids::SessionId;

/// Each player who is in the session at this time, in the sequence of the
/// session numbers.
///
/// One operation in the host gives the full list. A player can come or go
/// after the client half gets the list.
///
/// ```
/// use ironlark::client::prelude::*;
///
/// // A mod gets the numbers of some players in a message, and shows their
/// // names. `SessionId`, `Result`, `ui` and `session` come from the `prelude`
/// // import above.
/// async fn show(numbers: &[SessionId]) -> Result<()> {
///     let players = session::players().await?;
///     let mut text = String::new();
///     for number in numbers {
///         if let Some(player) = players.iter().find(|player| player.session_id == *number) {
///             text.push_str(&player.name);
///             text.push('\n');
///         }
///     }
///     ui::set_overlay_text(&text);
///     Ok(())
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
/// A message keeps a [`SessionId`], and this function gives the `Player`
/// again. It is one operation in the host.
///
/// ```
/// use ironlark::client::prelude::*;
///
/// // A message of the race tells the number of the player who is first.
/// // `Entity`, `SessionId`, `Result` and `session` come from the `prelude` import above.
/// async fn leader_body(leader: SessionId) -> Result<Option<Entity>> {
///     session::player_by_session_id(leader).await?.body().await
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

/// The player of this client, or `None` before the server gives this
/// client its player.
///
/// It is one operation in the host, with no wait for the world. The player
/// does not change while this client is in the session. Thus a mod can
/// keep it in a [`State`](crate::State) value after the first read.
///
/// ```
/// use ironlark::client::prelude::*;
///
/// // A mod shows a line only for the player of this client. `session` and
/// // `SessionId` come from the `prelude` import above.
/// fn is_this_client(leader: SessionId) -> bool {
///     session::local_player().is_some_and(|me| me.session_id == leader)
/// }
/// ```
pub fn local_player() -> Option<Player> {
    crate::host::session::local_player(Player::new)
}

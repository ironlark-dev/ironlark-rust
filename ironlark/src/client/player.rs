//! A player in the session, as the client half sees it.

use crate::Entity;
use crate::error::Result;
use crate::host::session;
use crate::ids::SessionId;
use crate::shared::user::User;

/// A player in the session, as the client half sees it.
///
/// [`session::local_player`](crate::client::session::local_player) gives the
/// player of this client: this machine reads the keys of that player. [`session::players`](crate::client::session::players)
/// gives each player in the session, and
/// [`session::player_by_session_id`](crate::client::session::player_by_session_id)
/// gives the player of a [`SessionId`] that a message keeps. The client half
/// reads the same players as the server half, with the same fields. The server
/// [`Player`](crate::server::Player) is a different type, with the reads and
/// the writes that only the server half has.
///
/// A `Player` stays correct while the player is in the session. After the
/// player goes out of the session, each read gives
/// [`Gone`](crate::ErrorKind::Gone).
///
/// On the body of the player of this client, the client selects the states
/// that its step reads. A mod reads the row of the body with
/// [`Entity::state_row`], and
/// [`world::enter_state_of_each`](crate::client::world::enter_state_of_each) moves
/// those states. Each input that the player sends gives them to the host.
///
/// ```
/// use ironlark::client::prelude::*;
///
/// // `session` and `Result` come from the `prelude` import above.
/// async fn has_a_body() -> Result<bool> {
///     match session::local_player() {
///         Some(me) => Ok(me.body().await?.is_some()),
///         // The server did not give this client its player at this time.
///         None => Ok(false),
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    /// The number of this player in the session. A message keeps this number.
    pub session_id: SessionId,
    /// The name that other players see. The host gives each player a name.
    /// Two players can have the same name, thus do not find a player by name.
    pub name: String,
    /// The account of this player, or `None` for a player with no account.
    pub user: Option<User>,
}

impl Player {
    pub(crate) fn new(session_id: SessionId, name: String, user: Option<User>) -> Self {
        Self {
            session_id,
            name,
            user,
        }
    }

    /// The body that this player controls at this time, or `None` when it
    /// controls no body.
    ///
    /// A player with no body is a usual condition, for example before the
    /// gamemode gives it a body. It is one operation in the host. Control can
    /// move to a different body between two ticks.
    ///
    /// ```
    /// use ironlark::client::prelude::*;
    ///
    /// // `session` and `Result` come from the `prelude` import above.
    /// async fn body_or_nothing() -> Result<()> {
    ///     let Some(me) = session::local_player() else {
    ///         return Ok(());
    ///     };
    ///     match me.body().await? {
    ///         Some(body) => log::info!("{} controls {body}", me.name),
    ///         None => log::info!("{} controls no body", me.name),
    ///     }
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Gone`](crate::ErrorKind::Gone) when the player went out of the session.
    pub async fn body(&self) -> Result<Option<Entity>> {
        session::body(self.session_id).await
    }
}

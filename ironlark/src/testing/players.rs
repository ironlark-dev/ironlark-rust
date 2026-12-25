//! The players of the session that a test gives, as a replacement for the players of a host.

use crate::Entity;
use crate::error::{Error, code};
use crate::ids::{ProfileId, SessionId};
use crate::shared::user::User;
use std::cell::{Cell, RefCell};

thread_local! {
    static PLAYERS: RefCell<Vec<FakePlayer>> = const { RefCell::new(Vec::new()) };
    static LOCAL: Cell<Option<SessionId>> = const { Cell::new(None) };
}

/// One player of the session that a test gives, as a replacement for a player of a host.
///
/// In a `cargo test`, there is no host and no session. Thus a test gives
/// the players. [`set_players`] puts a list of these into
/// the session of the test. [`into_player`](FakePlayer::into_player) makes the
/// [`Player`](crate::server::Player) that a hook gets.
///
/// A read gives the fields of the `FakePlayer` in the list with the same
/// [`session_id`](FakePlayer::session_id).
/// [`session::players`](crate::server::session::players) gives `session_id`,
/// `name` and `user` of each one. [`body`](crate::server::Player::body) gives
/// `body` and [`profile`](crate::server::Player::profile) gives `profile`. When
/// no `FakePlayer` in the list has that `session_id`, each read gives
/// [`Gone`](crate::ErrorKind::Gone), the same as for a player who went out of
/// a session.
///
/// A test can write each field. [`FakePlayer::new`] makes a player with a
/// name, and with no account, no `profile` and no body.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::testing::{FakePlayer, block_on, context, set_players};
///
/// // `Context`, `Player`, `Entity` and `SessionId` come from that `prelude`. In a
/// // session, the host makes them. Here, `context` and `into_player` make them.
/// async fn greet(_ctx: Context, player: Player) -> String {
///     match player.body().await {
///         Ok(Some(_)) => format!("welcome to the race, {}", player.name),
///         Ok(None) => format!("{} has no car", player.name),
///         Err(e) => format!("the car is not available: {e}"),
///     }
/// }
///
/// let racer = FakePlayer {
///     body: Some(Entity::new(40)),
///     ..FakePlayer::new(SessionId::new(3), "Ada")
/// };
/// let player = racer.clone().into_player();
/// let event = context(Tick::new(12), Tick::new(12));
///
/// set_players(vec![racer]);
/// assert_eq!(block_on(greet(event, player.clone())), "welcome to the race, Ada");
///
/// // The racer goes out of the session. The kept `Player` then gives `Gone`.
/// set_players(Vec::new());
/// assert!(block_on(greet(event, player)).starts_with("the car is not available"));
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct FakePlayer {
    /// The number of the player in the session.
    pub session_id: SessionId,
    /// The account of the player, or `None` for a player with no account.
    pub user: Option<User>,
    /// The `profile` that the player uses, or `None`.
    pub profile: Option<ProfileId>,
    /// The name that other players see.
    pub name: String,
    /// The body that the player controls, or `None`.
    pub body: Option<Entity>,
}

impl FakePlayer {
    /// A player with the name `name`, and with no account, no `profile` and no body.
    ///
    /// ```
    /// use ironlark::SessionId;
    /// use ironlark::testing::FakePlayer;
    ///
    /// let spectator = FakePlayer::new(SessionId::new(9), "Ada");
    /// assert_eq!(spectator.body, None);
    /// ```
    pub fn new(session_id: SessionId, name: &str) -> Self {
        Self {
            session_id,
            user: None,
            profile: None,
            name: name.to_string(),
            body: None,
        }
    }

    /// The [`Player`](crate::server::Player) that a hook gets for this player.
    ///
    /// Only a host can make a `Player`. Thus this function is the one procedure
    /// that makes one in a `cargo test`. It does not add the player to
    /// the session of the test. Give the list of players with [`set_players`].
    ///
    /// ```
    /// use ironlark::SessionId;
    /// use ironlark::testing::FakePlayer;
    ///
    /// let player = FakePlayer::new(SessionId::new(4), "Ada").into_player();
    /// assert_eq!(player.session_id, SessionId::new(4));
    /// ```
    pub fn into_player(self) -> crate::server::Player {
        crate::server::Player::new(self.session_id, self.name, self.user)
    }
}

/// Puts `players` into the session of the test, as a replacement for the
/// players that were there.
///
/// One use gives the full session. A test that adds or removes a player gives
/// the full list again.
/// [`session::players`](crate::server::session::players) gives the players in
/// this sequence.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::testing::{FakePlayer, block_on, set_players};
///
/// // Two players are in the lobby.
/// set_players(vec![
///     FakePlayer::new(SessionId::new(1), "Ada"),
///     FakePlayer::new(SessionId::new(2), "Grace"),
/// ]);
///
/// let names: Vec<String> = block_on(session::players())?
///     .into_iter()
///     .map(|player| player.name)
///     .collect();
/// assert_eq!(names, ["Ada", "Grace"]);
/// # Ok::<(), ironlark::Error>(())
/// ```
pub fn set_players(players: Vec<FakePlayer>) {
    PLAYERS.with(|stated| *stated.borrow_mut() = players);
}

/// Sets the number of the player of this client for the test. `None` is a
/// client that has no player from the server.
///
/// In a session, the server gives each client its player a short time after
/// the client comes into the session.
/// [`session::local_player`](crate::client::session::local_player) gives that player,
/// or `None` before it comes. In a `cargo test`, there is no server, thus the
/// test gives the number with this function. `session::local_player` then gives the
/// [`FakePlayer`] with the same number in [`set_players`], or `None` when the
/// list does not have it.
///
/// ```
/// use ironlark::client::prelude::*;
/// use ironlark::SessionId;
/// use ironlark::testing::{FakePlayer, set_local_player, set_players};
///
/// set_players(vec![FakePlayer::new(SessionId::new(5), "Ada")]);
/// set_local_player(Some(SessionId::new(5)));
/// assert_eq!(session::local_player().map(|me| me.name), Some("Ada".to_string()));
/// ```
pub fn set_local_player(session: Option<SessionId>) {
    LOCAL.with(|local| local.set(session));
}

/// The value that `read` gives for each player of the test, in the sequence of the list.
pub(crate) fn given_players<T>(read: impl FnMut(&FakePlayer) -> Option<T>) -> Vec<T> {
    PLAYERS.with(|given| given.borrow().iter().filter_map(read).collect())
}

/// The value that `read` gives for the player `session` of the test, or `None` when
/// no player of the test has that number.
pub(crate) fn given_player<T>(
    session: SessionId,
    read: impl FnOnce(&FakePlayer) -> T,
) -> Option<T> {
    PLAYERS.with(|given| {
        given
            .borrow()
            .iter()
            .find(|player| player.session_id == session)
            .map(read)
    })
}

pub(crate) fn given_local_player() -> Option<SessionId> {
    LOCAL.with(Cell::get)
}

/// The error of a read on a player who is not in the session of the test.
pub(crate) fn gone(session: SessionId) -> Error {
    Error::new(
        code::GONE,
        format!("player {session} is not in the session; give it with set_players"),
        Vec::new(),
    )
}

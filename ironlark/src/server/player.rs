//! A player in the session, as the server half sees it.

use crate::Entity;
use crate::error::Result;
use crate::host::session;
use crate::ids::{ProfileId, SessionId, UserId};
use crate::shared::user::User;
use core::fmt;

/// A player in the session: a person with an account, or a player with no
/// account.
///
/// A hook of the server half ([`hooks!`](crate::server::hooks)) gets the
/// `Player` of its `event`. [`session::players`](crate::server::session::players) gives each
/// player in the session.
/// [`session::player_by_session_id`](crate::server::session::player_by_session_id)
/// gives the player of a [`SessionId`] that a message or a
/// [`State`](crate::State) value keeps. The server
/// [`prelude`](crate::server::prelude) has [`session`](crate::server::session),
/// and it is the start of each read of the players.
///
/// # Keep the player
///
/// A `Player` stays correct while the player is in the session, the same as an
/// [`Entity`]. A mod can keep it in a `State` value and use it from a
/// different hook. After the player goes out of the session, each read gives
/// [`Gone`](crate::ErrorKind::Gone).
///
/// The host examines the permission of each write against the `event` in
/// progress, not against the `Player`. Thus a kept `Player` does not give a
/// write more permission than the hook has.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `Player`, `Context` and `Entity` come from the `prelude` import above.
/// // `ironlark::state!` declares the values that the mod keeps from one hook to the
/// // next. The code writes its full path, thus you can see where it comes from.
/// ironlark::state! {
///     static WAITING: Vec<Player> = Vec::new();
/// }
///
/// ironlark::server::hooks!(on_join, on_leave);
///
/// async fn on_join(_ctx: Context, player: Player) {
///     // The lobby keeps the `Player` until the next round starts.
///     WAITING.with_borrow_mut(|waiting| waiting.push(player));
/// }
///
/// async fn on_leave(_ctx: Context, player: Player, _reason: LeaveReason) {
///     WAITING.with_borrow_mut(|waiting| waiting.retain(|kept| kept.session_id != player.session_id));
/// }
///
/// // The lobby starts the round from a different hook, with the kept `Player` values.
/// async fn start_round(cars: Vec<Entity>) {
///     let waiting = WAITING.with_borrow_mut(std::mem::take);
///     for (player, car) in waiting.iter().zip(cars) {
///         if let Err(e) = player.control(car).await {
///             log::warn!("{} did not get a car: {e}", player.name);
///         }
///     }
/// }
/// ```
///
/// # The fields and the reads
///
/// The `Player` keeps its three fields, thus a read of a field is not an
/// operation in the host and gives no error. [`profile`](Player::profile),
/// [`body`](Player::body) and [`control`](Player::control) are each one
/// operation in the host.
///
/// [`profile`](Player::profile) is the `profile` that the player uses. Keep
/// data that must stay after the session with this number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    /// The number of this player in the session.
    ///
    /// Each player gets a new number when it comes into the session, and the
    /// session does not give the number to a different player. A message and a
    /// `State` map keep this number, and
    /// [`session::player_by_session_id`](crate::server::session::player_by_session_id)
    /// gives the `Player` again. The number is not a key to keep data after
    /// the session. Use [`profile`](Player::profile) for that data.
    pub session_id: SessionId,
    /// The name that other players see. The host gives each player a name.
    ///
    /// A name is for a person to read. Two players can have the same name,
    /// thus do not keep data by name and do not find a player by name.
    pub name: String,
    /// The account of this player, or `None` for a player with no account.
    /// The account does not change while the player is in the session.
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
}

pub(crate) async fn player_by_user_id(user_id: UserId) -> Result<Option<Player>> {
    crate::host::player::player_by_user_id(user_id).await
}

impl fmt::Display for Player {
    /// Writes the number of the player in the session. It is not an operation in the host.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "player#{}", self.session_id)
    }
}

/// The [`SessionId`] of the player, with no host operation. Thus a function that
/// gets `impl Into<SessionId>` accepts a `Player` or a `SessionId`.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `Player` and `SessionId` come from the `prelude`. A score table keeps the
/// // number of each player.
/// fn key_of_the_score(player: Player) -> SessionId {
///     SessionId::from(player)
/// }
/// ```
impl From<Player> for SessionId {
    fn from(player: Player) -> Self {
        player.session_id
    }
}

/// The [`SessionId`] of `&Player`, with no host operation. Thus
/// `send_to(&player)` sends to the player and keeps the `Player`.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `Player` and `SessionId` come from the `prelude`.
/// fn key_of_the_score(player: &Player) -> SessionId {
///     SessionId::from(player)
/// }
/// ```
impl From<&Player> for SessionId {
    fn from(player: &Player) -> Self {
        player.session_id
    }
}

/// The reads and the writes of one player.
impl Player {
    /// The `profile` that this player uses at this time, or `None`.
    ///
    /// Keep data that must stay after the session with this number. One
    /// account can have many `profile` values, and it can change the `profile`
    /// during the session. Thus read it again for each decision, and do not
    /// keep it across an `.await`. It is one operation in the host.
    ///
    /// The host gives `None` for each player. Write the `Some` branch too.
    /// [`Refusal::no_profile`](crate::Refusal::no_profile)
    /// tells a request that the player has no `profile`.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A race keeps the best time of each `profile`. `Player` and `ProfileId`
    /// // come from the `prelude` import above.
    /// async fn save_key(player: &Player) -> Result<Option<ProfileId>> {
    ///     player.profile().await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Gone`](crate::ErrorKind::Gone) when the player went out of the session.
    pub async fn profile(&self) -> Result<Option<ProfileId>> {
        crate::host::player::profile(self.session_id).await
    }

    /// The body that this player controls at this time, or `None` when it
    /// controls no body.
    ///
    /// A player with no body is a usual condition. The player gets a body a
    /// short time after it comes into the session. A gamemode can release a
    /// body and give the player a different body. The read is one
    /// operation in the host. A mod that keeps the body gets each change of
    /// body from [`on_control_changed`](crate::server::hooks), and does not
    /// read it again at each tick.
    ///
    /// The body is not a permission. [`Entity::set_component`] examines the
    /// permission of each write.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A race puts each car at the start line. `Player` and `Vec3` come from the
    /// // `prelude` import above.
    /// async fn to_the_start_line(player: &Player, start: Vec3) -> Result<()> {
    ///     match player.body().await? {
    ///         Some(car) => car.set_translation(start).await,
    ///         // The player has no car at this time. The next round gives one.
    ///         None => Ok(()),
    ///     }
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Gone`](crate::ErrorKind::Gone) when the player went out of the session.
    pub async fn body(&self) -> Result<Option<Entity>> {
        session::body(self.session_id).await
    }

    /// Gives the view and the input of this player to `body`.
    ///
    /// The keys of the player then move `body`, and the view of the player
    /// follows it. [`Player::body`] then gives `body`. A player controls one
    /// body at most, and a body has one player at most. Thus the body that the
    /// player controlled before is released and stays where it is. A body that
    /// a different player controlled is released from that player first.
    /// [`release`](Player::release) is the opposite operation.
    ///
    /// Only the gamemode of the session can give a body. A mod that gives a
    /// body to a player gets the view and the input of that person.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A team gives a new body to a player ten seconds after the old body falls.
    /// // `Player`, `Entity`, `SpawnPoint` and `Vec3` come from the `prelude` import
    /// // above. `declares!` makes `archetype::Door` from the manifest of this mod.
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// async fn give_a_new_body(player: &Player) -> Result<Entity> {
    ///     let at = SpawnPoint { position: Vec3::new(0.0, 0.0, 4.0), yaw: 0.0 };
    ///     let body = Entity::spawn(protocol::archetype::Door, at).await?;
    ///     player.control(body).await?;
    ///     Ok(body)
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// - [`Refused`](crate::ErrorKind::Refused) when this mod is not the
    ///   gamemode of the session.
    /// - [`Gone`](crate::ErrorKind::Gone) when the player went out of the
    ///   session, or when `body` is not in the world.
    /// - [`Other`](crate::ErrorKind::Other) when `body` is an entity of an
    ///   archetype that declares no shape.
    pub async fn control(&self, body: Entity) -> Result<()> {
        crate::host::entity::control(self.session_id, body).await
    }

    /// Stops the control of the body of this player. The body stays in the world.
    ///
    /// [`control`](Player::control) is the opposite operation.
    /// The view and the input of the player go off the body. The body stays where
    /// it is, and no player controls it. A body can thus stay after its player
    /// goes to a different body, for example a body that fell.
    ///
    /// The release does not change the rows of the body. A
    /// [`set_label`](Entity::set_label) line stays. A player that controls no
    /// body does not change.
    ///
    /// Only the gamemode of the session can release a body.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A mod leaves the car of a player at its position. `Player`
    /// // and `Result` come from the `prelude` import above.
    /// async fn leave_the_car(player: &Player) -> Result<()> {
    ///     player.release().await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// - [`Refused`](crate::ErrorKind::Refused) when this mod is not the
    ///   gamemode of the session.
    /// - [`Gone`](crate::ErrorKind::Gone) when the player went out of the
    ///   session.
    pub async fn release(&self) -> Result<()> {
        crate::host::entity::release(self.session_id).await
    }
}

#[cfg(test)]
mod tests {
    use crate::server::session;
    use crate::testing::{FakePlayer, block_on, set_players};
    use crate::{Entity, ErrorKind, SessionId};

    #[test]
    fn a_kept_player_reads_its_body_until_it_goes_out() {
        let racer = FakePlayer {
            body: Some(Entity::new(40)),
            ..FakePlayer::new(SessionId::new(3), "Ada")
        };
        let kept = racer.clone().into_player();
        set_players(vec![racer]);
        assert_eq!(block_on(kept.body()), Ok(Some(Entity::new(40))));

        set_players(Vec::new());
        for read in [
            block_on(kept.body()).map(drop),
            block_on(kept.profile()).map(drop),
            block_on(session::player_by_session_id(kept.session_id)).map(drop),
        ] {
            assert_eq!(read.map_err(|e| e.kind()), Err(ErrorKind::Gone));
        }
    }
}

//! Identity and compact-id newtypes. The wire carries plain numbers, a wide id
//! as two 64-bit halves and a compact id as one `u32`, and the
//! non-interchange between kinds lives here, in the types.
//!
//! Nothing here hands out its insides. Every id a mod names something with
//! prints itself, so no mod writes `.0` to show a number, and no mod can pass a
//! tick where a session id belongs.

use core::fmt;
use core::ops::Sub;
mod compact;
mod wide;

pub use compact::{
    AnimationId, ArchetypeId, ComponentId, FieldId, HookId, ModelId, RequestId, RigSpecId,
    SignalId, SoundId, SourceId, StateId, StateMachineId,
};
pub use wide::{EventId, ProfileId, UserId};

/// The number of a player in the session. It refers to a
/// [`Player`](crate::server::Player).
///
/// The field [`session_id`](crate::server::Player::session_id) of a `Player`
/// has it. A message, a [`State`](crate::State) value and the key of a map
/// keep this number, and
/// [`session::player_by_session_id`](crate::server::session::player_by_session_id)
/// gives the `Player` again. A [`Cause::Player`](crate::Cause::Player) and a
/// [`PhysicsObject::Player`](crate::PhysicsObject::Player) also have it. The
/// two halves use the same number for one player.
///
/// The session gives a new number to each player that comes into it, and it
/// does not give one number two times. A player with no account also has a
/// number.
///
/// It is not a key to keep data after the session. The same person gets a new
/// number in the next session. Use [`ProfileId`] for that data.
///
/// A message sends the number in a field of the type `ironlark.SessionId`.
/// The schema of the message writes `import "ironlark/options.proto";`, and
/// the Rust field then has the type `SessionId`.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `SessionId`, `Context` and `Player` come from the server
/// // `prelude` import above. A team keeps the score of each player by its number.
/// ironlark::state! {
///     static SCORES: std::collections::BTreeMap<SessionId, u32> = std::collections::BTreeMap::new();
/// }
///
/// ironlark::server::hooks!(on_join, on_leave);
///
/// async fn on_join(_ctx: Context, player: Player) {
///     SCORES.with_borrow_mut(|scores| scores.insert(player.session_id, 0));
/// }
///
/// async fn on_leave(_ctx: Context, player: Player, _reason: LeaveReason) {
///     SCORES.with_borrow_mut(|scores| scores.remove(&player.session_id));
/// }
/// ```
///
/// # A number of a player who went out
///
/// The session does not give the number to a different player. A read of
/// [`session::player_by_session_id`](crate::server::session::player_by_session_id)
/// and each read on a kept `Player` give [`Gone`](crate::ErrorKind::Gone).
/// [`SendSignalTo::send_to`](crate::server::SendSignalTo::send_to) gives `Ok`,
/// and the host does not send the signal. Thus a mod removes a player from its data in
/// [`on_leave`](crate::server::hooks), as the example shows.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SessionId(u64);

impl SessionId {
    /// The id as the session minted it, for a test or a fixture.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }
}

/// The number, for a log or a test. A message sends the `SessionId` in a field
/// of the type `ironlark.SessionId`.
impl From<SessionId> for u64 {
    fn from(id: SessionId) -> Self {
        id.0
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Debug for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SessionId({})", self.0)
    }
}

/// One fixed step of the simulation, counted from the session's start.
///
/// Two of them arrive with every event on [`Context`](crate::Context), the tick
/// it was raised on and the tick the handler is running on. Subtracting the
/// first from the second is the event's age in ticks, which is the one
/// arithmetic a mod does with these.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `Context` contains the two ticks, and it comes from the server `prelude`
/// // import above. When you subtract two ticks, the result is a `u64`.
/// fn queued_for(ctx: Context) -> u64 {
///     ctx.now - ctx.raised_at
/// }
/// ```
///
/// It names nothing. A wide id identifies a thing and a compact id numbers a
/// declared name. A tick is a position on the session's own clock, so it
/// compares and orders and hands out no number to key anything on. Compare two
/// that arrived together, on one event. A tick is its own machine's count, so
/// one taken from a client half and one taken from the server half are two
/// clocks rather than one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tick(u64);

impl Tick {
    /// A tick number, for a test or a fixture. The host supplies the real ones.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    // The test host does not use it.
    #[allow(dead_code)]
    pub(crate) const fn number(self) -> u64 {
        self.0
    }
}

impl Sub for Tick {
    type Output = u64;

    /// How many ticks lie between two of them, as a plain `u64`. Never
    /// negative. An earlier tick subtracted from a later one is the distance,
    /// and the other way round is zero rather than a wrap.
    fn sub(self, earlier: Self) -> u64 {
        self.0.saturating_sub(earlier.0)
    }
}

impl fmt::Display for Tick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Debug for Tick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Tick({})", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_id_prints_as_a_uuid() {
        let id = EventId::new(0x0198_e0c1_7a2b_7c3d_9e4f_a0b1_c2d3_e4f5);
        assert_eq!(id.to_string(), "0198e0c1-7a2b-7c3d-9e4f-a0b1c2d3e4f5");
        assert_eq!(
            UserId::new(0).to_string(),
            "00000000-0000-0000-0000-000000000000"
        );
    }

    #[test]
    fn an_age_is_the_distance_between_two_ticks() {
        assert_eq!(Tick::new(70) - Tick::new(54), 16);
        assert_eq!(
            Tick::new(54) - Tick::new(70),
            0,
            "a handler must never see an event raised in the future"
        );
    }
}

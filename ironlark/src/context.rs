//! The event a hook is handling, and what the host answers about it.

use crate::error::Result;
use crate::ids::{EventId, SessionId, SourceId, Tick};

/// The event a hook is handling, handed to it as its first argument.
///
/// Every hook but `init` opens with one, on both halves of a mod
/// ([`server::hooks!`](crate::server::hooks) and
/// [`client::hooks!`](crate::client::hooks)), and every handler registered under
/// a declared name in either realm. `init` is the exception, because nothing has
/// happened at the moment it runs.
///
/// It names one event and it says when. The name is [`id`](Context::id),
/// minted once where the event was born and identical on every mod that hears
/// it and on both halves. The when is two ticks, [`raised_at`](Context::raised_at)
/// and [`now`](Context::now), whose difference is how far behind the world the
/// handler is running.
///
/// Those facts are fields, because ordering and lag compensation read them on
/// every event and a field costs nothing. Everything else the host says about
/// an event is a question instead, [`cause`](Context::cause) among them,
/// because few handlers ask and a call is paid only where it is made.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `Context` comes from the `prelude` import above. A client half has the same
/// // hook, with the same first value.
/// ironlark::server::hooks!(on_tick);
///
/// async fn on_tick(ctx: Context, _dt: f32) {
///     // When you subtract two ticks, the result is a number of ticks.
///     let age = ctx.now - ctx.raised_at;
///     if age > 8 {
///         log::warn!("step {} was handled {age} ticks late", ctx.id);
///     }
/// }
/// ```
///
/// It is `Copy` and carries no borrow, so passing it down into a helper costs
/// nothing and needs no lifetime.
///
/// # What the age is for
///
/// The host measures the same difference. On the server half, an event it
/// delivers far enough behind the tick it was raised on still arrives, because
/// a mod's bookkeeping needs it, but it no longer lets the mod reach the
/// participant the event is about. A handler that acts on somebody's body reads
/// the age first and does bookkeeping only when it is large.
///
/// # A context outlives its event and stops answering
///
/// Nothing reclaims a `Context` the way the host reclaims a
/// [`Player`](crate::server::Player). The three facts stay readable forever, so
/// a mod may keep one in a [`State`](crate::State) cell and print the id of an
/// event long finished. The questions are the part that expires. The host
/// answers about the event in flight and refuses about any other, so a stashed
/// context asked one hook later is refused rather than answered for whatever is
/// running now.
///
/// That refusal reads as [`Refused`](crate::ErrorKind::Refused) in a session
/// and in a test on the machine you develop on, where no event is in flight.
///
/// # The field set is final
///
/// The fields never grow. The contract carries them as a record, and a record
/// cannot gain a field without every already-built mod failing to load.
/// Everything the host later learns to say about an event arrives as another
/// question taking [`id`](Context::id), which is why the id is a field in the
/// first place.
///
/// # The functions for messages
///
/// This type does not send or get a message. The host starts a hook of the mod
/// to tell it a fact. A mod tells a fact with
/// the method `send` of a signal
/// ([`server::SendSignal`](crate::server::SendSignal)). The declaration of the
/// signal tells which halves get it. A client half sends a request to its
/// server half with the method `send` of the request
/// ([`SendRequest`](crate::client::SendRequest)). The server half replies with
/// the function that it gave to
/// [`respond`](crate::protocol::RequestSpec::respond).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context {
    /// This event's identity, the same on every mod that hears it and on both
    /// halves of each. Every question about the event takes it.
    ///
    /// A version 7 UUID, so it sorts by the time it was minted and is already
    /// a valid trace identifier. Putting it in a log line is what lets one
    /// happening be followed across two mods and two machines.
    pub id: EventId,
    /// The tick the event happened on.
    ///
    /// This is the world the event belongs to. A shot is judged against it
    /// rather than against the world the packet landed in, and two events
    /// delivered out of order are re-sorted by it. For a step it is the step's
    /// own number.
    pub raised_at: Tick,
    /// The tick this handler is running on.
    ///
    /// Equal to [`raised_at`](Context::raised_at) only when nothing queued in
    /// between, so `ctx.now - ctx.raised_at` is the event's age in ticks.
    pub now: Tick,
}

/// Who caused an event, as [`Context::cause`] answers it.
///
/// The set is closed, so a match over it needs no arm for something unknown.
/// It answers WHO,
/// which is why a node (a where) and a timer (a when) are absent. Behind a
/// timer stands the mod that armed it.
///
/// It belongs to no realm and both preludes carry it, because both halves are
/// handed a [`Context`] and both may ask.
///
/// # Where each case comes from
///
/// The step is [`Engine`](Cause::Engine). A touch by an item that is not a
/// player is also `Engine`, because the world caused it. A player that went
/// out of the session is `Engine` too, because the host sees only that the
/// connection stopped. `on_join`, a push of a key, a request from a client half
/// and a touch by the body of a player are [`Player`](Cause::Player). A signal
/// in one half, and a signal to the client halves, are [`Mod`](Cause::Mod).
///
/// # What is not built
///
/// The host does not give [`Operator`](Cause::Operator) or
/// [`Platform`](Cause::Platform). A `match` must have an arm for each of them.
/// These arms do not operate.
///
/// ```
/// // This line imports `Context`, `Entity`, `PhysicsObject`,
/// // `ContactEdge`, `Vec3` and `Cause`.
/// use ironlark::server::prelude::*;
///
/// ironlark::server::hooks!(on_contact);
///
/// async fn on_contact(
///     ctx: Context,
///     _target: Entity,
///     _other: PhysicsObject,
///     _point: Vec3,
///     _edge: ContactEdge,
/// ) {
///     // No cause is not an error. On the server, the host cannot always tell the cause.
///     match ctx.cause() {
///         Ok(Some(Cause::Player(who))) => log::info!("{who} walked into it"),
///         Ok(Some(Cause::Engine)) => log::info!("the physics did it"),
///         Ok(Some(_)) | Ok(None) => {}
///         Err(e) => log::warn!("the cause is not answerable here: {e}"),
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// The engine itself rather than anybody: the step, and physics acting on
    /// its own.
    Engine,
    /// A participant, as the number that addresses them. A client half's
    /// request is this too. Everything from a client arrives bound to the
    /// participant who sent it, and everything from a client is assumed forged.
    Player(SessionId),
    /// Another mod's server half, as the id the host stamped on it. Compare it
    /// against a [`SourceId`](crate::SourceId) from
    /// [`resolve::source`](crate::server::resolve::source) to make policy of
    /// it. One integer compare is the whole of "only the gamemode commands me".
    Mod(SourceId),
    /// A human with server authority, acting out of band. Which one is an audit
    /// fact and is not carried here.
    Operator,
    /// The platform: an entitlement, a settlement, a ban.
    Platform,
}

/// What a handler may ask the host about the event it is inside.
impl Context {
    /// Answers who caused this event, as one of the [`Cause`] cases.
    ///
    /// A call rather than a field, and a cheap one. The host answers out of the
    /// event it is already holding, without touching the world, which is why it
    /// does not await. Ask it where a decision turns on the cause, a gate or an
    /// audit line, and skip it everywhere else.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // `Cause`, `Context` and `Player` come from the `prelude` import above.
    /// ironlark::server::hooks!(on_join);
    ///
    /// async fn on_join(ctx: Context, player: Player) {
    ///     match ctx.cause() {
    ///         Ok(Some(Cause::Player(who))) => {
    ///             log::info!("{player} arrived, and {who} is who did it")
    ///         }
    ///         Ok(Some(cause)) => log::info!("{player} arrived, caused by {cause:?}"),
    ///         Ok(None) => log::info!("{player} arrived, and this realm cannot say who by"),
    ///         Err(e) => log::warn!("{} is not the event in flight: {e}", ctx.id),
    ///     }
    /// }
    /// ```
    ///
    /// `Ok(None)` is the answer where the realm cannot name a cause. A client
    /// half does not know the participant sitting at its own machine, so a key
    /// edge delivered there carries none.
    ///
    /// Refuses when this is not the event in flight, which is the whole of what
    /// it refuses for. Both halves may ask.
    pub fn cause(&self) -> Result<Option<Cause>> {
        crate::host::context::cause_of(self.id)
    }
}

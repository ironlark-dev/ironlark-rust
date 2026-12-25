#[cfg(doc)]
use super::{Error, Refusal};

/// What a refusal was about.
///
/// This is the reading of [`Error::code`], and the thing to match on. The code
/// itself is the host's number and belongs in a log line rather than in a
/// condition. A code this SDK does not name arrives as
/// [`Other`](ErrorKind::Other) with the number intact, so an unknown refusal
/// is still a refusal a mod can handle rather than a panic or a lost error.
///
/// The type is `#[non_exhaustive]`. Thus a `match` on it must have a `_` arm.
///
/// Each variant below states what it means and where it is issued.
///
/// # Which codes the host sends
///
/// The codes that read as [`Refused`](ErrorKind::Refused),
/// [`TooLarge`](ErrorKind::TooLarge),
/// [`NotDeclared`](ErrorKind::NotDeclared),
/// [`Overloaded`](ErrorKind::Overloaded),
/// [`NotCarried`](ErrorKind::NotCarried), [`NoTransition`](ErrorKind::NoTransition),
/// [`Gone`](ErrorKind::Gone), [`Unavailable`](ErrorKind::Unavailable) and
/// [`AlreadyInState`](ErrorKind::AlreadyInState), and
/// its own failure code, which reads as [`Other`](ErrorKind::Other). Anything
/// outside that set is a host domain code and reads as
/// [`Other`](ErrorKind::Other) too, with the number left intact.
///
/// On an [`Entity`](crate::Entity), a verb the reach rule refuses and a number
/// the session never minted both answer [`Refused`](ErrorKind::Refused), and the
/// message says which. A player who left answers [`Gone`](ErrorKind::Gone).
///
/// # What no kind covers
///
/// The host does not load a mod with a declaration that the host cannot
/// do, for example a sequence of messages that it cannot give. No half of
/// that mod operates, thus the mod gets no [`Error`]. The log of the session
/// gives the name of the declaration.
///
/// # What is not built
///
/// In a `cargo test`, a player kept after its hook ends gives a reply. In a
/// session, it gives an error.
///
/// ```
/// // This line imports `Context`, `Player`, `Entity`, `ErrorKind`, `Vec3` and `Rgba`.
/// use ironlark::server::prelude::*;
///
/// ironlark::server::hooks!(on_interact);
///
/// async fn on_interact(
///     _ctx: Context,
///     _player: Player,
///     target: Entity,
///     _hit_point: Vec3,
///     _distance: f32,
/// ) {
///     let red = Rgba { r: 1.0, g: 0.2, b: 0.2, a: 1.0 };
///     if let Err(e) = target.set_base_color(red).await {
///         // Select the step from `kind`, and read the message for more data.
///         match e.kind() {
///             ErrorKind::Gone => log::info!("the door is gone already"),
///             ErrorKind::Refused => log::warn!("not this mod's door: {e}"),
///             // The list of `ErrorKind` values can become larger. Thus a `match` on it must have this arm.
///             _ => log::error!("the door did not redden: {e}"),
///         }
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// A well-formed act the host declined anyway. Several unrelated things
    /// arrive under it, and the message is the only thing that tells them
    /// apart.
    ///
    /// On [`SendRequest::send`](crate::client::SendRequest::send), the reply to
    /// a request of a client half: the handler's own [`Refusal`], forwarded with the
    /// host's prefix naming which mod refused which request. The same kind
    /// comes back when the answering half is not running at all, when it is
    /// too slow to do the request, and when that half stopped with an error.
    ///
    /// On [`Context::cause`](crate::Context::cause), a question about an event
    /// that is not the one being handled. It answers only about the event in
    /// flight, so a context kept past its handler refuses instead of reporting
    /// whatever ran last.
    ///
    /// On a verb on an [`Entity`](crate::Entity), an act the reach rule does not
    /// admit, as [`Entity::set_component`](crate::Entity::set_component) states it.
    Refused,
    /// A payload over the host's byte cap, refused whole.
    ///
    /// A signal ([`server::SendSignal`](crate::server::SendSignal),
    /// [`client::SendSignal`](crate::client::SendSignal),
    /// [`SendSignalTo`](crate::server::SendSignalTo)) and a request
    /// ([`SendRequest`](crate::client::SendRequest)) have the same limit and
    /// give this error.
    /// Nothing goes out truncated or in part, and the cap and the size that
    /// arrived are both in the message.
    ///
    /// The session's table of field paths has a cap of its own, and a mod that
    /// resolves paths it invents rather than paths a component has will exhaust
    /// it. [`resolve::field`](crate::server::resolve::field) answers this kind
    /// from then on, saying the table is full rather than blaming the path.
    TooLarge,
    /// A name no enabled mod declares, or an id this session does not carry.
    ///
    /// Each session gives numbers to the names. A number is correct
    /// only in the session that gave it. Thus
    /// [`resolve`](crate::server::resolve) gives this error for a signal,
    /// request, sound, component, field path or source that no enabled mod
    /// declares. This includes a name of the other realm, and a name of a
    /// different type. A verb gives this error for a number that this session
    /// did not give. A mod also gets this error when it gives the field number
    /// of one component to a different component.
    NotDeclared,
    /// The host took nothing, because it is carrying as much as it will.
    ///
    /// A raise is synchronous and its `Ok` means the host accepted it, so this
    /// is the answer when it cannot: a full queue, a full inbox at the other
    /// end, or a mod that has spent the raises its budget allows for one tick.
    /// It is typed rather than a silent shed precisely so a mod can tell the
    /// difference between having announced something and only having tried.
    ///
    /// It says try again, unlike every other kind here. The condition is a
    /// moment's, not a mistake's: the next tick has a fresh budget and a queue
    /// that has drained. What it does not say is which of the two happened, so
    /// a mod tuning how much it raises reads the message.
    Overloaded,
    /// The entity does not carry the state machine of the state asked for.
    ///
    /// [`Entity::enter_state`](crate::Entity::enter_state) answers it, and so
    /// does a play whose [`until`](crate::server::AnimationPlay::until) names a
    /// state of a machine the body does not carry. The message names the
    /// entity's archetype, the machine and the state. An entity carries the
    /// machines its archetype's `state-machines` names.
    NotCarried,
    /// The state machine allows no move from the state it is in to the state
    /// asked for, and [`Error::state`] reads the state it is in.
    ///
    /// [`Entity::enter_state`](crate::Entity::enter_state) answers it.
    /// The machine's `transitions` say which moves it allows, and the message
    /// names the machine and both states.
    NoTransition,
    /// The entity or the player the call named has left, for good.
    ///
    /// Every verb on an [`Entity`](crate::Entity) answers it once that entity
    /// has left the world, and every verb naming a player answers it once they
    /// have left the session. It never turns into anything else, so a mod drops
    /// the number from whatever it keeps.
    Gone,
    /// The entity the call named is not here now, and may come back.
    ///
    /// A [`part`](crate::Entity::part) answers it while the model its body
    /// shows lacks the part's path, and answers again once a model with that
    /// path is shown. Keep the number and ask again later.
    Unavailable,
    /// The body is in a state the play names as ending it, so the play does
    /// not start, and [`Error::state`] reads which.
    ///
    /// Only a play with [`until`](crate::server::AnimationPlay::until)
    /// answers it, whether it starts at once or after its file has loaded.
    /// [`Entity::enter_state`](crate::Entity::enter_state) never does: a
    /// machine already in the state asked for answers that state as a move.
    AlreadyInState,
    /// The move was decided while the machine was in one state, and the machine
    /// has left it, so the move was not made, and [`Error::state`] reads the
    /// state the machine is in now: `None` when it runs in none.
    ///
    /// [`world::enter_state_of_each`](crate::server::world::enter_state_of_each)
    /// answers it for an item whose `from` the machine is no longer in, because
    /// something else moved it between the read the move was decided on and
    /// the move. Read again and decide again.
    Stale,
    /// A player controls the entity and its step reads the machine, so the
    /// peer of that player decides the machine's state and the server realm's
    /// move was not made.
    ///
    /// [`world::enter_state_of_each`](crate::server::world::enter_state_of_each) and
    /// [`Entity::enter_state`](crate::Entity::enter_state) answer it from the
    /// server realm for a machine a `state-factors` record names, or one
    /// `held-inputs` moves, on a body a player controls. That player's own
    /// client decides those states, so the state stays as it is: move it from
    /// the mod's client code, which runs on that player's machine. A mod that
    /// judges every body from its server code and the controlled one from its
    /// client code reads this answer as the expected one and moves on.
    DecidedByPlayer,
    /// A code this SDK does not name. Read [`Error::code`] and the message.
    ///
    /// In a session, the host gives this value when the host cannot do its
    /// work. Examples are a connection that closed and a reply that the mod
    /// did not get. The host also gives this value when the world does not
    /// accept a write. Examples are a number that is not `f32::is_finite`, a
    /// component that the entity does not have, and a body that this mod
    /// cannot change. For this value, read the message.
    ///
    /// Code zero is not a code of the host. The SDK gives it for a message that
    /// `prost` cannot read or write and for a verb when no session is open. It also
    /// gives it for a field from the world with an incorrect shape.
    Other,
}

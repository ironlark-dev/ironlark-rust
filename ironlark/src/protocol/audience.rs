//! Who hears a signal, as the three types a declaration can name.

/// Who hears a signal: the one fact every signal declaration answers.
///
/// A signal has no addressee. Where it lands and whether it leaves the machine
/// are one fact with three values, and an author writes it as the single token
/// of `option (ironlark.signal)` in the mod's `protocol.proto`. It reaches Rust
/// as [`SignalSpec::Audience`](super::SignalSpec::Audience), written by
/// [`declares!`](crate::declares).
///
/// It is a type and not a value, because a limit on a function can examine a
/// type. [`SendSignalTo::send_to`](crate::server::SendSignalTo::send_to) accepts
/// only [`Clients`], and
/// [`client::SendSignal::send`](crate::client::SendSignal::send) accepts only
/// [`ClientMods`]. Thus a signal with an incorrect `Audience` is a compile error,
/// and not an error during a session. [`SentByServer`], [`SentByClient`] and
/// [`SentToOnePlayer`] are these limits.
///
/// The trait is sealed. The three types below are the whole set, because the
/// schema's own enum is closed and a fourth would be a platform change rather
/// than something a mod can declare.
///
/// ```
/// use ironlark::protocol::{Clients, SignalSpec};
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // The line above that the page does not show is
/// // `mod protocol { ironlark::declares!(); }`, as a mod writes it. In the schema
/// // of this example, `message Latch` has `option (ironlark.signal) = CLIENTS`.
///
/// // A function that accepts only a signal that goes from the server to the
/// // clients. `send_to` has the same limit.
/// fn only_crossing<S: SignalSpec<Audience = Clients>>() -> &'static str {
///     S::NAME
/// }
///
/// assert_eq!(only_crossing::<protocol::Latch>(), "latch");
/// ```
///
/// # Nothing refuses
///
/// These are types, and the one place they are read is a bound. What a wrong
/// audience gets is a compile error at the verb, and that verb's page says so.
pub trait Audience: sealed::Sealed {}

/// The audience that stays on the server realm's bus: one mod's server half
/// announcing to the other server halves in the same process.
///
/// It is one of the three markers [`Audience`] admits, and a marker is a type a
/// declaration names rather than a value a call site passes. An author writes it
/// as `option (ironlark.signal) = SERVER_MODS;` on the message in the mod's
/// `protocol.proto`, and [`declares!`](crate::declares) turns that line
/// into `type Audience = ServerMods` on the payload type's
/// [`SignalSpec`](super::SignalSpec) impl. The option line is what declares a
/// signal at all, so it is always written, value included.
///
/// The raise never leaves the machine and never reaches a screen. What it is for
/// is one mod telling the others that something happened in the world the server
/// owns — a door opened, a round ended — so a second mod can act on it without
/// either mod importing the other's code. A client half is told by a separate
/// raise carrying [`Clients`].
///
/// A server half sends it with the method
/// [`send`](crate::server::SendSignal::send) of the message. It does not
/// go to one player with
/// [`SendSignalTo::send_to`](crate::server::SendSignalTo::send_to), because it
/// does not go to a client. That is a compile error. A server half gets it with
/// [`observe`](super::SignalSpec::observe).
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::protocol::{ServerMods, SignalSpec};
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // The line that the page does not show is
/// // `mod protocol { ironlark::declares!(); }`, as a mod writes it. The schema of
/// // this example has:
/// //
/// // `message Opened {`
/// // `option (ironlark.signal) = SERVER_MODS;`
/// // `string name = 1;`
/// // `}`
/// //
/// // The result is `protocol::Opened`, with the `Audience` type `ServerMods`.
/// // `SendSignal` comes from the server `prelude`.
///
/// // A verb of the SDK uses the same `SignalSpec<Audience = ServerMods>` form. The
/// // `Audience` is a type because the compiler can then examine it.
/// fn on_the_server_bus<S: SignalSpec<Audience = ServerMods>>() -> &'static str {
///     S::NAME
/// }
/// assert_eq!(on_the_server_bus::<protocol::Opened>(), "opened");
///
/// // The line of the author. The message is the only value, and the verb reads the
/// // `Audience` from its type.
/// fn say_it_opened(name: String) {
///     if let Err(e) = (protocol::Opened { name }).send() {
///         log::warn!("no other server half heard the door: {e}");
///     }
/// }
/// ```
///
/// # Nothing refuses
///
/// It is a type, and only a limit on a function examines it. Thus an incorrect
/// `Audience` is a compile error. Two errors come from the host:
///
/// - A client half that uses this name gets an error, because a client half
///   does not send or get a signal of the server halves.
/// - The host does not accept a declaration of this `Audience` with
///   `option (ironlark.transit.keep) = NEWEST;`. Only a signal to the clients
///   can replace a signal that the host did not send yet.
///
/// The two errors come at the first use of the name: the first
/// [`observe`](super::SignalSpec::observe) or the first send.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ServerMods;

/// The audience that stays on the client bus of the machine that raised it: one
/// client half announcing to the other client halves running beside it.
///
/// It is one of the three markers [`Audience`] admits, and a marker is a type a
/// declaration names rather than a value a call site passes. An author writes it
/// as `option (ironlark.signal) = CLIENT_MODS;` on the message in the mod's
/// `protocol.proto`, and [`declares!`](crate::declares) turns that line
/// into `type Audience = ClientMods` on the payload type's
/// [`SignalSpec`](super::SignalSpec) impl.
///
/// It is the one audience a client half may raise. The announcement reaches the
/// client halves on this one machine that observed the name and goes no further:
/// no other participant hears it, and no server half does. What it is for is two
/// client halves that should not name each other, a [`ui`](crate::client::ui) mod painting what a
/// gameplay mod noticed, without either taking the other as a dependency.
///
/// A client half sends it with
/// [`client::SendSignal::send`](crate::client::SendSignal::send), and that
/// method accepts only this `Audience`. A client half gets it with
/// [`observe`](super::SignalSpec::observe). Only the server half sends a signal
/// to the machine of a different player, with the `Audience` [`Clients`].
///
/// ```
/// use ironlark::client::prelude::*;
/// use ironlark::protocol::{ClientMods, SignalSpec};
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // The line that the page does not show is
/// // `mod protocol { ironlark::declares!(); }`, as a mod writes it. The schema of
/// // this example has:
/// //
/// // `message Aimed {`
/// // `option (ironlark.signal) = CLIENT_MODS;`
/// // `string at = 1;`
/// // `}`
/// //
/// // The result is `protocol::Aimed`, with the `Audience` type `ClientMods`.
/// // `SendSignal` comes from the client `prelude`, and the code below writes the same limit.
///
/// // The `Audience` limit of the verb, written here. The compiler examines it.
/// fn stays_on_this_machine<S: SignalSpec<Audience = ClientMods>>() -> &'static str {
///     S::NAME
/// }
/// assert_eq!(stays_on_this_machine::<protocol::Aimed>(), "aimed");
///
/// // The author writes the message, and no data about where it goes.
/// fn tell_the_overlay(at: String) {
///     if let Err(e) = (protocol::Aimed { at }).send() {
///         log::warn!("nothing on this machine heard it: {e}");
///     }
/// }
/// ```
///
/// # Nothing refuses
///
/// It is a type, and only a limit on a function examines it. Thus an incorrect
/// `Audience` is a compile error, also for a server half that sends this
/// signal ([`SentByServer`]). The host does not accept a declaration of this
/// `Audience` with `option (ironlark.transit.keep) = NEWEST;`. Only a signal to
/// the clients can replace a signal that the host did not send yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClientMods;

/// The audience that crosses the network: the server half announcing to every
/// participant's client half.
///
/// It is one of the three markers [`Audience`] admits, and a marker is a type a
/// declaration names rather than a value a call site passes. An author writes it
/// as `option (ironlark.signal) = CLIENTS;` on the message in the mod's
/// `protocol.proto`, and [`declares!`](crate::declares) turns that line
/// into `type Audience = Clients` on the payload type's
/// [`SignalSpec`](super::SignalSpec) impl.
///
/// The authority raises it and the screens hear it. This is how a mod's server
/// half tells its own client half, and every other mod's client half that
/// observed the name, what the world now looks like. The two halves of one mod
/// compile against the same `protocol.proto`, so the type at both ends is one
/// type.
///
/// A server half sends it with two methods.
/// [`server::SendSignal::send`](crate::server::SendSignal::send) sends it to
/// all players.
/// [`SendSignalTo::send_to`](crate::server::SendSignalTo::send_to) sends it to
/// one player, for example a player who connects. `send_to` accepts only this
/// `Audience`, because a signal of a different `Audience` does not go to a
/// client.
///
/// It is also the one audience that may declare supersession. A message adding
/// `option (ironlark.transit.keep) = NEWEST;` tells the host a newer raise may
/// replace an older one still in flight, which is what high-rate state wants,
/// and the host serves that only on the network path this audience takes. The
/// payload cap is the smaller one there, because such a raise rides a path
/// where one message cannot be split, and a payload over it is refused at the
/// raise as [`TooLarge`](crate::ErrorKind::TooLarge) naming the cap it was
/// measured against.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::protocol::{Clients, SignalSpec};
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // The line that the page does not show is
/// // `mod protocol { ironlark::declares!(); }`, as a mod writes it. The schema of
/// // this example has:
/// //
/// // `message Latch {`
/// // `option (ironlark.signal) = CLIENTS;`
/// // `bool open = 1;`
/// // `}`
/// //
/// // The result is `protocol::Latch`, with the `Audience` type `Clients`. `SendSignal`,
/// // `SendSignalTo`, `Context` and `Player` come from the server `prelude`.
///
/// ironlark::server::hooks!(on_join);
///
/// // `send_to` uses a limit of this `Audience`. Here it is written out.
/// fn crosses_the_network<S: SignalSpec<Audience = Clients>>() -> &'static str {
///     S::NAME
/// }
/// assert_eq!(crosses_the_network::<protocol::Latch>(), "latch");
///
/// async fn on_join(_ctx: Context, player: Player) {
///     // The new player did not get the signals that the mod sent before. Thus the mod tells only that player.
///     if let Err(e) = (protocol::Latch { open: false }).send_to(player) {
///         log::warn!("the joiner was not told the door state: {e}");
///     }
/// }
///
/// // The same message, and this time to all screens in the session.
/// fn tell_everyone(open: bool) {
///     if let Err(e) = (protocol::Latch { open }).send() {
///         log::warn!("no screen was told the door moved: {e}");
///     }
/// }
/// ```
///
/// # Nothing refuses
///
/// It is a type, and only a limit on a function examines it. Thus a client half
/// that sends this signal gets a compile error ([`SentByClient`]). Only the
/// server half sends a signal to a different machine. The page of
/// [`server::SendSignal`](crate::server::SendSignal) gives the errors of a send.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Clients;

impl Audience for ServerMods {}
impl Audience for ClientMods {}
impl Audience for Clients {}

/// An [`Audience`] that a server half sends to: [`ServerMods`] and [`Clients`].
///
/// [`server::SendSignal::send`](crate::server::SendSignal::send) accepts only a
/// signal whose audience has this trait. A server half that sends a signal for
/// [`ClientMods`] gets a compile error with this text.
///
/// A function of a mod can have the same limit:
///
/// ```
/// use ironlark::protocol::{SentByServer, SignalSpec};
/// use ironlark::server::SendSignal;
///
/// // A lift sends each signal two times. The function accepts each signal that a server
/// // half can send.
/// fn send_two_times<S: SignalSpec>(signal: &S) -> ironlark::Result<()>
/// where
///     S::Audience: SentByServer,
/// {
///     signal.send()?;
///     signal.send()
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "a server half does not send a signal for `{Self}`",
    label = "only a client half sends this signal",
    note = "a server half sends a signal for `ServerMods` or `Clients`. Send this signal from the client half, or change its `option (ironlark.signal)` line in `protocol.proto`"
)]
pub trait SentByServer: Audience {}

/// The one [`Audience`] that a client half sends to: [`ClientMods`].
///
/// [`client::SendSignal::send`](crate::client::SendSignal::send) accepts only a
/// signal whose audience has this trait. A client half that sends a signal for
/// a different audience gets a compile error with this text.
///
/// A function of a mod can have the same limit:
///
/// ```
/// use ironlark::client::SendSignal;
/// use ironlark::protocol::{SentByClient, SignalSpec};
///
/// // A lamp sends each signal two times. The function accepts each signal that a client
/// // half can send.
/// fn send_two_times<S: SignalSpec>(signal: &S) -> ironlark::Result<()>
/// where
///     S::Audience: SentByClient,
/// {
///     signal.send()?;
///     signal.send()
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "a client half does not send a signal for `{Self}`",
    label = "only the server half sends this signal",
    note = "a client half sends only a signal for `ClientMods`. To change the world, send a request to the server half"
)]
pub trait SentByClient: Audience {}

/// The one [`Audience`] that a signal to one player can have: [`Clients`].
///
/// [`SendSignalTo::send_to`](crate::server::SendSignalTo::send_to) accepts only
/// a signal whose audience has this trait. A signal for a different audience
/// does not go to a client, thus it has no player to go to.
///
/// A function of a mod can have the same limit:
///
/// ```
/// use ironlark::protocol::{SentToOnePlayer, SignalSpec};
/// use ironlark::server::{Player, SendSignalTo};
///
/// // A quiz tells each player in a list the same fact.
/// fn tell_each<S: SignalSpec>(signal: &S, players: &[Player]) -> ironlark::Result<()>
/// where
///     S::Audience: SentToOnePlayer,
/// {
///     for player in players {
///         signal.send_to(player)?;
///     }
///     Ok(())
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "`send_to` does not send a signal for `{Self}`",
    label = "this signal does not go to the clients",
    note = "`send_to` sends a signal for `Clients` to one player. Use `send` for this signal"
)]
pub trait SentToOnePlayer: Audience {}

impl SentByServer for ServerMods {}
impl SentByServer for Clients {}
impl SentByClient for ClientMods {}
impl SentToOnePlayer for Clients {}

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::ServerMods {}
    impl Sealed for super::ClientMods {}
    impl Sealed for super::Clients {}
}

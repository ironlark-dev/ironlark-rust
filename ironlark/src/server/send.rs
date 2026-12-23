use crate::Result;
use crate::ids::SessionId;
use crate::protocol::{SentByServer, SentToOnePlayer, SignalSpec};

/// The method `send` of a signal in a server half.
///
/// A signal is a message that a mod declares in its `protocol.proto` file with
/// `option (ironlark.signal)`. [`declares!`](crate::declares) makes a Rust
/// type for it, with a [`SignalSpec`] `impl`. This trait gives that type the
/// method `send`. The server `prelude` gives the trait, thus a server half
/// writes `Pressed { target }.send()?` with no other import.
///
/// The `option (ironlark.signal)` line also gives the
/// [`Audience`](SignalSpec::Audience) of the signal. A server half sends a
/// signal for one of two `Audience` types:
///
/// - [`ServerMods`](crate::protocol::ServerMods): the server halves of the
///   other mods get it. The signal does not go to a client.
/// - [`Clients`](crate::protocol::Clients): the client halves on the machine of
///   each player get it.
///
/// A signal has no reply. Each half that started [`SignalSpec::observe`] for
/// the signal gets it, also the half that sent it.
///
/// To tell a state to the clients, send the full state and not only the
/// change. Then a client that connects after the start is correct after one
/// signal.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // In your mod, write `mod protocol { ironlark::declares!(); }` here. The
/// // `protocol.proto` file of the mod has:
/// //
/// // `message Latch { option (ironlark.signal) = CLIENTS; bool open = 1; }`
/// //
/// // `declares!` makes the type `protocol::Latch` from it. `SendSignal`, `Context`,
/// // `Player`, `Entity` and `Vec3` come from the `prelude`.
/// ironlark::server::hooks!(on_interact);
///
/// async fn on_interact(
///     _ctx: Context,
///     _player: Player,
///     _target: Entity,
///     _hit_point: Vec3,
///     _distance: f32,
/// ) {
///     // The mod sends the full state of the door to all screens.
///     if let Err(e) = (protocol::Latch { open: true }).send() {
///         log::warn!("the door state did not go out: {e}");
///     }
/// }
/// ```
///
/// [`SendSignalTo::send_to`] sends the same signal to one player.
///
/// # The signals of a different mod
///
/// A mod can send a signal that a different mod declares. It imports the
/// schema of that mod into the `protocol.proto` file of the mod that sends. The
/// host does not examine who declared the signal. The host writes the
/// [`SourceId`](crate::SourceId) of the mod that sent it in each signal. Thus
/// the function that `observe` starts can examine who sent it.
///
/// A signal from [`init`](crate::server::hooks) is correct. The host
/// keeps it until all server halves are loaded, and then it gives the signals in
/// their sequence.
///
/// # Errors
///
/// - [`TooLarge`](crate::ErrorKind::TooLarge): the message is larger than the
///   limit of the host. No part of it goes out. A signal with
///   [`Keep::Newest`](crate::protocol::Keep::Newest) has the smaller limit,
///   because the host does not divide it into parts. The error gives the
///   limit.
/// - [`NotDeclared`](crate::ErrorKind::NotDeclared): no mod of the session
///   declares the name, or the signal is for the other half.
/// - [`Other`](crate::ErrorKind::Other): the host has too much work. Its queue
///   is full, or the mod sent more signals in this tick than the host accepts.
///
/// `Ok` tells that the host accepted the signal. It does not tell that a mod
/// got it.
///
/// [`client::SendSignal`](crate::client::SendSignal) is a different trait with the same name, for
/// a client half. A signal for
/// [`ClientMods`](crate::protocol::ClientMods) is a compile error here:
///
/// ```compile_fail,E0277
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `Aimed` has `option (ironlark.signal) = CLIENT_MODS`.
/// fn tell(at: String) -> Result<()> {
///     protocol::Aimed { at }.send()
/// }
/// ```
pub trait SendSignal: SignalSpec {
    /// Sends this signal in one host operation. The SDK keeps the space for
    /// the data, and uses it again for each subsequent signal.
    fn send(&self) -> Result<()>
    where
        Self::Audience: SentByServer,
    {
        crate::protocol::signal::signal(self)
    }
}

impl<S: SignalSpec> SendSignal for S {}

/// The method `send_to` of a signal in a server half: a signal to one player.
///
/// [`SendSignal::send`] sends a signal to the clients of all players. This
/// method sends the same signal to the client of one player, and the other
/// players do not get it. The server `prelude` gives the trait.
///
/// It is for a player who connects. That client did not get the signals that
/// the mod sent before, and the next signal can come after a long time.
///
/// `player` is a [`Player`](crate::server::Player) or a [`SessionId`]. A
/// `Player` gives its `SessionId` with no host operation.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // In your mod, write `mod protocol { ironlark::declares!(); }` here. The
/// // `protocol.proto` file of the mod has:
/// //
/// // `message Latch { option (ironlark.signal) = CLIENTS; bool open = 1; }`
/// //
/// // `SendSignalTo`, `Context` and `Player` come from the `prelude`.
/// ironlark::state! {
///     static OPEN: bool = false;
/// }
///
/// ironlark::server::hooks!(on_join);
///
/// async fn on_join(_ctx: Context, player: Player) {
///     let state = protocol::Latch { open: OPEN.get() };
///     if let Err(e) = state.send_to(player) {
///         log::warn!("the new player did not get the door state: {e}");
///     }
/// }
/// ```
///
/// Only a signal for [`Clients`](crate::protocol::Clients) goes to one player.
/// A signal for [`ServerMods`](crate::protocol::ServerMods) does not go to a
/// client, thus it is a compile error:
///
/// ```compile_fail,E0277
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `Opened` has `option (ironlark.signal) = SERVER_MODS`.
/// fn tell(player: Player, name: String) -> Result<()> {
///     protocol::Opened { name }.send_to(player)
/// }
/// ```
///
/// A client half does not have this trait. A client sends no signal to a
/// different machine.
///
/// # Errors
///
/// The same as [`SendSignal::send`]. The player is not one of the causes. `Ok`
/// tells that the host accepted the signal. If the player is not in the
/// session, the host writes a `warn` line in its log, and the mod gets no error.
pub trait SendSignalTo: SignalSpec {
    /// Sends this signal to the client of one player, in one host operation.
    /// The SDK uses the same space for the data as [`SendSignal::send`].
    fn send_to(&self, player: impl Into<SessionId>) -> Result<()>
    where
        Self::Audience: SentToOnePlayer,
    {
        crate::protocol::signal::signal_to(player.into(), self)
    }
}

impl<S: SignalSpec> SendSignalTo for S {}

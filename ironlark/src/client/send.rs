use core::future::Future;

use crate::Result;
use crate::protocol::{RequestSpec, SentByClient, SignalSpec};

/// The method `send` of a signal in a client half.
///
/// A signal is a message that a mod declares in its `protocol.proto` file with
/// `option (ironlark.signal)`. [`declares!`](crate::declares) makes a Rust
/// type for it, with a [`SignalSpec`] `impl`. This trait gives that type the
/// method `send`. The client `prelude` gives the trait, thus a client half
/// writes `Aimed { at }.send()?` with no other import.
///
/// A client half sends only a signal for
/// [`ClientMods`](crate::protocol::ClientMods). The other client halves on the
/// same machine get it, if they started [`SignalSpec::observe`] for it. The
/// signal does not go to a different machine or to a server half. Thus two
/// client halves can tell each other a fact, and each one does not have the
/// code of the other.
///
/// ```
/// use ironlark::client::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // In your mod, write `mod protocol { ironlark::declares!(); }` here. The
/// // `protocol.proto` file of the mod has:
/// //
/// // `message Aimed { option (ironlark.signal) = CLIENT_MODS; string at = 1; }`
/// //
/// // `declares!` makes the type `protocol::Aimed` from it. `SendSignal` and
/// // `Context` come from the `prelude`.
/// async fn tell_the_lamp(_ctx: Context, at: String) {
///     if let Err(e) = (protocol::Aimed { at }).send() {
///         log::warn!("no half on this machine got the signal: {e}");
///     }
/// }
/// ```
///
/// A signal for [`ServerMods`](crate::protocol::ServerMods) or
/// [`Clients`](crate::protocol::Clients) is a compile error here. The server
/// half sends these signals. To change the world, a client half sends a
/// request with [`SendRequest::send`].
///
/// ```compile_fail,E0277
/// use ironlark::client::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `Latch` has `option (ironlark.signal) = CLIENTS`.
/// fn tell(open: bool) -> Result<()> {
///     protocol::Latch { open }.send()
/// }
/// ```
///
/// [`server::SendSignal`](crate::server::SendSignal) is a different trait with the same name, for
/// the server half. A client half does not send a signal to
/// one player, thus `send_to` is a compile error here:
///
/// ```compile_fail,E0599
/// use ironlark::client::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// fn tell(session: SessionId, at: String) -> Result<()> {
///     protocol::Aimed { at }.send_to(session)
/// }
/// ```
///
/// # Errors
///
/// - [`TooLarge`](crate::ErrorKind::TooLarge): the message is larger than the
///   limit of the host. No part of it goes out.
/// - [`NotDeclared`](crate::ErrorKind::NotDeclared): no mod of the session
///   declares the name, or the signal is for the other half.
/// - [`Other`](crate::ErrorKind::Other): the host has too much work. Its queue
///   is full, or the mod sent more signals in this tick than the host accepts.
///
/// `Ok` tells that the host accepted the signal. It does not tell that a mod
/// got it.
pub trait SendSignal: SignalSpec {
    /// Sends this signal in one host operation. The SDK keeps the space for
    /// the data, and uses it again for each subsequent signal.
    fn send(&self) -> Result<()>
    where
        Self::Audience: SentByClient,
    {
        crate::protocol::signal::signal(self)
    }
}

impl<S: SignalSpec> SendSignal for S {}

/// The method `send` of a request to the server half of this mod.
///
/// A request is an `rpc` in the `service Server` block of the `protocol.proto`
/// file of the mod. [`declares!`](crate::declares) makes a Rust type for
/// its message, with a [`RequestSpec`] `impl`. This trait gives that type the
/// method `send`. The client `prelude` gives the trait.
///
/// The `.await` gives the reply of the server half, as the
/// [`Response`](RequestSpec::Response) type of the `rpc`. The server half
/// replies with [`RequestSpec::respond`]. A client half changes the world only
/// with a request, because the server half makes the decision for each change.
///
/// ```
/// use ironlark::client::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // In your mod, write `mod protocol { ironlark::declares!(); }` here. The
/// // `protocol.proto` file of the mod has:
/// //
/// // `service Server { rpc Open(OpenRequest) returns (Latch); }`
/// // `message OpenRequest { uint32 force = 1; }`
/// //
/// // `declares!` makes the types `protocol::OpenRequest` and `protocol::Latch`.
/// // `SendRequest`, `Context`, `InputEdge`, `ErrorKind` and `ui` come from the `prelude`.
/// use protocol::OpenRequest;
///
/// // A hook of the author. The manifest gives the keys that start it.
/// async fn pressed(_ctx: Context, edge: InputEdge) {
///     if edge != InputEdge::Pressed {
///         return;
///     }
///     match (OpenRequest { force: 1 }).send().await {
///         Ok(latch) if latch.open => ui::set_overlay_text("door: open"),
///         Ok(_) => ui::set_overlay_text("door: stuck"),
///         Err(e) if e.kind() == ErrorKind::Refused => {
///             ui::set_overlay_text("door: locked");
///             log::info!("the server half did not open the door: {e}");
///         }
///         Err(e) => log::warn!("the request did not get to the server half: {e}"),
///     }
/// }
/// ```
///
/// The host sends a request only to the mod that declares it. Thus the two
/// types are in the `protocol.proto` file of that mod, and its two halves use
/// the same file.
///
/// A server half does not have this trait, because no half is above it.
///
/// # A request keeps the time of the last key push
///
/// The host writes in each request the time of the last key push that a hook
/// of this half got. When a key of these hooks is down, the host writes the
/// time of the request. For a short time after the push, the server half can
/// play an animation or show a model on the body of that player. The page of
/// [`Entity::set_component`](crate::Entity::set_component) gives the rule. Send the request
/// from the hook that got the push, or while its key is down.
///
/// # Errors
///
/// - [`Refused`](crate::ErrorKind::Refused): the reply of the server half is a
///   [`Refusal`](crate::Refusal), and the error has its text. Also, the request
///   did not get to the server half. For example, no mod declares the name, or
///   that mod does not operate. Or that mod has too much work, or the player
///   sent requests too fast. The message of the error tells the cause.
/// - [`TooLarge`](crate::ErrorKind::TooLarge): the message is larger than the
///   limit of the host. The host does not send it.
/// - [`NotDeclared`](crate::ErrorKind::NotDeclared): no mod of the session
///   declares the name.
/// - [`Other`](crate::ErrorKind::Other): the connection to the host closed, or
///   the reply did not come in the time limit of the host. Also, the reply is
///   not the `Response` type.
///
/// In a `cargo test`, the request goes to the
/// [`respond`](RequestSpec::respond) function of the server half of this mod.
/// Thus a test can examine the two halves together.
pub trait SendRequest: RequestSpec {
    /// Sends this request in one host operation, and gives the reply. The SDK
    /// makes one new list for the data of each request, because the host
    /// operation gets the list.
    fn send(&self) -> impl Future<Output = Result<Self::Response>> {
        crate::protocol::request::request(self)
    }
}

impl<R: RequestSpec> SendRequest for R {}

//! The declaration of a signal, and the two sends that read it.

use crate::context::Context;
use crate::error::Result;
use crate::ids::{SessionId, SourceId};
use crate::protocol::{Audience, Transit, resolved, send_encoded};
use core::future::Future;
use prost::Message;

/// A declared signal: one name, one payload type, who hears it and how the
/// host is to carry it.
///
/// [`declares!`](crate::declares) writes this impl on the payload type
/// itself, from a message carrying `option (ironlark.signal)` in the mod's
/// `protocol.proto`. The declaration rides on the type that travels, so the
/// value an author constructs is the whole of what a verb needs.
///
/// A signal has no reply. Each half that started [`observe`](Self::observe)
/// for the name gets it, also the half that sent it.
/// [`Audience`](Self::Audience) tells which halves can get it.
///
/// The two halves send a signal with the method `send` of the message. The traits
/// [`server::SendSignal`](crate::server::SendSignal) and
/// [`client::SendSignal`](crate::client::SendSignal) give that method.
/// [`SendSignalTo`](crate::server::SendSignalTo) sends a signal to the client
/// of one player. [`observe`](Self::observe) is the other end, in the two
/// halves.
///
/// An author does not write this `impl`. An author writes the schema, and then
/// the message: each method reads the declaration from the type of the message.
///
/// ```
/// use ironlark::protocol::{Clients, SignalSpec};
/// use ironlark::server::SendSignal;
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
/// // The result is `protocol::Latch`, with the `impl` below.
/// assert_eq!(<protocol::Latch as SignalSpec>::NAME, "latch");
///
/// // The `Audience` is a type. Thus the compiler can examine it.
/// fn crossing<S: SignalSpec<Audience = Clients>>() {}
/// crossing::<protocol::Latch>();
///
/// // The line of the author: only the message. `send` finds the other data.
/// fn tell_every_screen(open: bool) {
///     if let Err(e) = (protocol::Latch { open }).send() {
///         log::warn!("nobody was told the door moved: {e}");
///     }
/// }
/// ```
///
/// # Errors
///
/// The first use of the type gives [`NotDeclared`](crate::ErrorKind::NotDeclared) when the
/// schemas of the session do not have [`NAME`](Self::NAME), or have it in the other half.
/// [`observe`](Self::observe) can give that error to no function, thus it writes the error
/// in the log. The page of [`server::SendSignal`](crate::server::SendSignal) gives each other
/// error.
pub trait SignalSpec: Message + Default {
    /// Who hears it, as one of [`ServerMods`](super::ServerMods),
    /// [`ClientMods`](super::ClientMods) or [`Clients`](super::Clients).
    type Audience: Audience;

    /// The declared name, as a manifest and a qualified id spell it: the proto
    /// message name with a word boundary at each capital, so `PlayerPositions`
    /// declares `player-positions`.
    const NAME: &'static str;

    /// How the host is to carry it. See [`Transit`].
    const TRANSIT: Transit;

    /// Hears this signal, in either realm: the handler runs whenever the name
    /// this type declares is raised.
    ///
    /// The registration opens with the payload type, so the line names the
    /// signal and nothing else has to. `handler` is given the event, the
    /// raiser's host-stamped [`SourceId`], and the payload already decoded into
    /// `Self`. There is no table to build and nothing to install afterwards:
    /// the call resolves the declared name, tells the host this half wants it,
    /// and the handler is live when the call returns.
    ///
    /// A closure needs no type annotations, because `Self` settles the third
    /// argument before the body is read:
    ///
    /// ```
    /// use ironlark::client::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // In your mod, write `mod protocol { ironlark::declares!(); }` here. The line
    /// // that the page does not show is the result of this line
    /// //
    /// // `message Latch { option (ironlark.signal) = CLIENTS; bool open = 1; }`
    /// //
    /// // in the `protocol.proto` file of the mod. It gives the message type, and the
    /// // `SignalSpec` `impl` with the declared name `latch`. `Context`,
    /// // `SourceId`, `SignalSpec` and `ui` come from the `prelude`.
    /// use protocol::Latch;
    ///
    /// ironlark::client::hooks!(init);
    ///
    /// async fn init() {
    ///     // A function with a name. All halves, small or large, can use this form.
    ///     Latch::observe(shown);
    /// }
    ///
    /// async fn shown(_ctx: Context, _from: SourceId, latch: Latch) {
    ///     ui::set_overlay_text(if latch.open { "door: open" } else { "door: shut" });
    /// }
    ///
    /// // The same function, written in the line with `|_context, _from, latch|`. `latch` is a `Latch`, because
    /// // `Latch::observe` tells the type.
    /// Latch::observe(|_context, _from, latch| async move {
    ///     ui::set_overlay_text(if latch.open { "open" } else { "shut" });
    /// });
    /// ```
    ///
    /// One registration covers every route the name can arrive by. A raise on
    /// this machine's own bus and one that crossed the network from a server
    /// half reach a half through the same export, so there is no second thing
    /// to register for the crossing case. Which realm hears the name at all is
    /// the declaration's [`Audience`](Self::Audience), not this call's.
    ///
    /// A borrowed signal is observed the same way. The type another mod's
    /// schema declares arrives under its owner, `protocol::acme_doors::Latch`,
    /// carrying the qualified name the host resolves it by, and `observe` on it
    /// reads like `observe` on this mod's own.
    ///
    /// # When to register, and what a second one does
    ///
    /// [`init`](crate::server::hooks) is the usual place, and it is
    /// not the only legal one. A subscription is idempotent and a handler may
    /// be registered at any moment a mod is running, so a half that starts
    /// listening once a round begins is a mod written the way it reads.
    ///
    /// Registering the same signal again REPLACES the handler and writes a
    /// `debug` line saying so. That is how a half swaps behaviour without a
    /// branch inside one handler; it is also what a half that registers in two
    /// places gets, and the log line is where that shows up.
    ///
    /// # What refuses
    ///
    /// Nothing, because there is nobody to refuse to: registering answers no
    /// [`Result`](crate::Result). What can go wrong is the name — one no
    /// enabled mod declares, or one declared for the other realm — and that
    /// arrives as an `error` line naming the signal, written at this call. The
    /// handler is not installed and the signal is simply never heard.
    ///
    /// The payload is the other thing that can be wrong, and it is wrong per
    /// arrival rather than per registration. Bytes that do not decode as `Self`
    /// are dropped with a `warn` naming the signal, so one raiser's bad payload
    /// costs this handler one delivery and nothing else. A signal arriving with
    /// no handler at all is warned about once per name and raiser, never once
    /// per raise.
    fn observe<F, Fut>(handler: F)
    where
        F: Fn(Context, SourceId, Self) -> Fut + 'static,
        Fut: Future<Output = ()> + 'static,
    {
        crate::host::dispatch::observe::<Self, F, Fut>(handler);
    }
}

/// Resolve first so a name this session does not carry costs no encode.
pub(crate) fn signal<P: SignalSpec>(signal: &P) -> Result<()> {
    let id = resolved::signal(P::NAME)?;
    send_encoded(signal, |bytes| crate::host::signal::signal::<P>(id, bytes))
}

pub(crate) fn signal_to<P: SignalSpec>(to: SessionId, signal: &P) -> Result<()> {
    let id = resolved::signal(P::NAME)?;
    send_encoded(signal, |bytes| {
        crate::host::signal::signal_to::<P>(to, id, bytes)
    })
}

//! The raise double: records what was raised, and delivers it on demand.

use super::refuse_over_cap;
use crate::context::Context;
use crate::error::Result;
use crate::ids::SessionId;
use crate::protocol::{SignalSpec, Transit};
use std::cell::RefCell;

thread_local! {
    static SIGNALS: RefCell<Vec<RaisedSignal>> = const { RefCell::new(Vec::new()) };
}

/// One raise the code under test made: which signal, who hears it, whether it
/// was narrowed, and what it carried.
///
/// [`SendSignal::send`](crate::server::SendSignal::send) and
/// [`SendSignalTo::send_to`](crate::server::SendSignalTo::send_to) make this
/// record. The one difference is the player that `send_to` sends to, in
/// [`to`](RaisedSignal::to).
///
/// [`take_signals`] drains these, in the order they were raised. Nothing was
/// delivered: a session would have carried each one to its subscribers, and here
/// the raise stopped at this record. Handing
/// [`payload`](RaisedSignal::payload) to [`dispatch_signal`] is how a test
/// carries it the rest of the way.
///
/// Reading the payload back is [`prost`] decoding against the
/// declared type, which is what proves the mod put the right values in rather
/// than merely that it raised something.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::prost::Message;
/// use ironlark::testing::take_signals;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // The line that the page does not show is `mod protocol { ironlark::declares!(); }`,
/// // as a mod writes it. `Latch` declares `option (ironlark.signal) = CLIENTS`.
/// // Thus `send_to` accepts it. `SendSignal`, `SendSignalTo` and `SessionId` come from
/// // the server `prelude`. `Message` gives `decode` to a type that the SDK made.
/// fn tell_the_joiner_then_everyone(joiner: SessionId) {
///     if let Err(e) = (protocol::Latch { open: false }).send_to(joiner) {
///         log::warn!("the joiner was not told the door state: {e}");
///     }
///     if let Err(e) = (protocol::Latch { open: true }).send() {
///         log::warn!("no screen was told the door moved: {e}");
///     }
/// }
///
/// tell_the_joiner_then_everyone(SessionId::new(11));
///
/// let raised = take_signals();
/// // Examine the count first. A loop on an empty list does no checks, and the test does not find an error.
/// assert_eq!(raised.len(), 2);
///
/// // The declared name, as `message Latch` in the schema writes it.
/// assert_eq!(raised[0].name, "latch");
/// // One field tells the players. `Some(who)` is a signal to one player.
/// assert_eq!(raised[0].to, Some(SessionId::new(11)));
/// assert_eq!(raised[1].to, None);
///
/// // Examine the data that the mod put in the signal, and not only that it sent one.
/// let Ok(shut) = protocol::Latch::decode(&raised[0].payload[..]) else {
///     panic!("a recorded payload is what the raise encoded");
/// };
/// assert!(!shut.open);
/// ```
///
/// # Nothing refuses
///
/// It is a record a drain hands over, so there is no call here to turn down. The
/// refusal a raise can meet happens before the record exists: a payload over the
/// host's byte cap is refused whole, and nothing is recorded for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaisedSignal {
    /// The declared name, as the payload type's own declaration spells it.
    pub name: &'static str,
    /// How the host is to carry it, from the declaration. A raise cannot
    /// choose this, so it is here for the one assertion that is not circular:
    /// that a mod raising high-rate state declared it supersedable, and a mod
    /// raising a one-shot did not.
    pub transit: Transit,
    /// The one participant's machine it was narrowed to, or `None` for the
    /// whole audience.
    pub to: Option<SessionId>,
    /// The encoded payload, ready to hand to [`dispatch_signal`].
    pub payload: Vec<u8>,
}

/// The double's body for both raise verbs, reading the declaration off the
/// signal's own spec. `to` is `None` for the whole audience.
pub(crate) fn signal<S: SignalSpec>(to: Option<SessionId>, payload: &[u8]) -> Result<()> {
    refuse_over_cap(payload)?;
    SIGNALS.with(|s| {
        s.borrow_mut().push(RaisedSignal {
            name: S::NAME,
            transit: S::TRANSIT,
            to,
            payload: payload.to_vec(),
        });
    });
    Ok(())
}

/// Drains the raises the code under test made.
///
/// Each signal that the code sent with
/// [`SendSignal::send`](crate::server::SendSignal::send) or
/// [`SendSignalTo::send_to`](crate::server::SendSignalTo::send_to) after the
/// last drain, in their sequence, as [`RaisedSignal`] rows. The buffer is emptied, so a
/// second call answers with what has happened since.
///
/// Assert on [`name`](RaisedSignal::name) and [`to`](RaisedSignal::to) here,
/// and hand [`payload`](RaisedSignal::payload) to [`dispatch_signal`] when the
/// test wants a subscriber to act on it.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::testing::take_signals;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // A signal to one player: the client of that player gets it, and the other
/// // players do not. A send of a signal does not wait. Thus there is no `.await` here.
/// fn tell_one(who: SessionId) {
///     if let Err(e) = (protocol::Latch { open: false }).send_to(who) {
///         log::warn!("the door state did not go out: {e}");
///     }
/// }
///
/// let only = SessionId::new(11);
/// tell_one(only);
///
/// let raised = take_signals();
/// // Examine the count first. A loop on an empty list does no checks, and the test does not find an error.
/// assert_eq!(raised.len(), 1);
/// assert_eq!(raised[0].name, "latch");
/// assert_eq!(raised[0].to, Some(only));
/// assert!(take_signals().is_empty());
/// ```
///
/// # What raising does here, and what it does in a session
///
/// The double encodes the payload, refuses it if it is over the host's byte
/// cap, records it and answers `Ok`. Nothing is delivered, neither to a
/// subscriber nor to this mod's own other half. So an `Ok` says the payload
/// encoded and the mod decided to raise it, and nothing about anyone hearing
/// it — which is nearly what `Ok` says in a session, where it says the host
/// took the raise.
///
/// A session refuses three things this cannot. A mod raising more in one tick
/// than its budget allows is refused typed, and no number of raises refuses
/// here. A signal id the session cannot name is refused, where native
/// resolution mints an id for any string. And a signal declaring
/// [`Keep::Newest`](crate::protocol::Keep::Newest) is measured against the
/// smaller of the host's two caps, where the double knows one cap and applies
/// it to every raise, so a superseding payload between the two sizes is
/// recorded here and refused in a game. A session also qualifies the name with
/// the mod that declared it, where the recorded name is the bare one the
/// declaration spells.
pub fn take_signals() -> Vec<RaisedSignal> {
    SIGNALS.with(|s| s.borrow_mut().drain(..).collect())
}

/// Delivers a raised signal to this mod, as the engine's `on-signal` would.
///
/// One export carries every signal in both realms, so this is one verb for
/// every route: a signal that stayed on the server realm's bus, one that stayed
/// on this machine's client bus, and one that crossed the network from a server
/// half. A subscriber registers its handler with
/// [`observe`](crate::protocol::SignalSpec::observe) on the payload type, and a
/// session enters that handler with the signal, the raising mod's host-stamped
/// id and the bytes. This is that entry, performed by the test.
///
/// The signal is named by its own payload type rather than by a string, so a
/// misspelling cannot reach here: it is a compile error instead of a delivery
/// that quietly finds no handler. `source` is the raising mod's full id, which
/// is a run-time string because it names another mod. `payload` is encoded
/// bytes, and the only way to obtain them is to have a raise produce them.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::testing::{block_on, context, dispatch_signal, take_signals};
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // The name of this mod, `"acme:doors"` below, is the `<author>/<mod>` folder where it is installed.
/// ironlark::state! {
///     static SEEN: Vec<String> = Vec::new();
/// }
///
/// // The hook gets the message directly. The host writes the source.
/// async fn on_opened(_ctx: Context, from: SourceId, fact: protocol::Opened) {
///     if resolve::source("acme:doors") == Ok(from) {
///         SEEN.with_borrow_mut(|seen| seen.push(fact.name));
///     }
/// }
///
/// protocol::Opened::observe(on_opened);
///
/// // `send` records the data. Here, the test gives the signal to the hook.
/// assert!((protocol::Opened { name: "front".to_string() }).send().is_ok());
///
/// let event = context(Tick::new(30), Tick::new(30));
/// for raised in take_signals() {
///     block_on(dispatch_signal::<protocol::Opened>(event, "acme:doors", raised.payload));
/// }
///
/// assert_eq!(SEEN.with_borrow_mut(|seen| seen.clone()), vec!["front".to_string()]);
/// ```
///
/// # What delivery checks here, and what a session checks
///
/// This is one of the doubles that does the thing rather than refusing or
/// pretending. The handler really runs, on the [`Context`] the test chose. What
/// is missing is every gate around it:
///
/// - **Subscription is not enforced.** Registering an observer subscribes on
///   the wasm build and does nothing here, so any registered handler is
///   reachable. In a session the bus fans a signal only to the mods that
///   subscribed to that name.
/// - **Self-delivery is the test's choice.** A session delivers to every
///   subscriber including the raiser. Here nothing is delivered until the test
///   delivers it, so the loop above is what self-delivery looks like.
/// - **Any source resolves.** Native resolution mints an id for whatever string
///   it is first given, so a mod id a session would refuse as not enabled is
///   accepted here. A misspelled `source` becomes a different id, and a handler
///   gating on origin then stays quiet.
/// - **Nothing is superseded or reordered.** A declaration asking for the
///   newest raise to supersede an older one is served by the host, and here
///   every delivery the test makes is made.
pub async fn dispatch_signal<S: SignalSpec>(context: Context, source: &str, payload: Vec<u8>) {
    let from = match crate::shared::resolve::source(source) {
        Ok(id) => id,
        Err(e) => panic!("test signal from unresolvable source {source}: {e}"),
    };
    match crate::protocol::resolved::signal(S::NAME) {
        Ok(id) => crate::host::dispatch::dispatch_signal(context, id, from, payload).await,
        Err(e) => panic!("test signal on unresolvable name {}: {e}", S::NAME),
    }
}

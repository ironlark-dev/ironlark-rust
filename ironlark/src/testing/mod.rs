//! Running a mod's own handlers under `cargo test`, with no session present.
//!
//! The crate compiles for two targets. Built for `wasm32-wasip2` a host verb is
//! a real import and the engine answers it. Built for the machine an author
//! develops on there is no engine, so every host verb carries a second body
//! that answers without one, and the traffic those bodies accept lands in the
//! buffers this module drains. What a mod proves that way is its own logic: the
//! choices its handlers make, its refusals, and the traffic it decides to raise.
//!
//! A test has one shape. Give the session, operate the hook, and then examine
//! the result. [`FakePlayer`] gives one player. [`set_players`] gives the
//! players of the session. [`context`] gives the `event`. [`block_on`]
//! operates the hook, and [`take_signals`] gives the signals that it sent.
//!
//! ```
//! use ironlark::server::prelude::*;
//! use ironlark::testing::{FakePlayer, block_on, context, take_signals};
//! # mod protocol { ironlark::declares!("doctest/mod.toml"); }
//! // The line that the page does not show is `mod protocol { ironlark::declares!(); }`,
//! // as a mod writes it. It makes the message types, and for each declaration a type
//! // with its rules. `Latch` declares `option (ironlark.signal) = CLIENTS`. Thus all
//! // client halves of this mod get it.
//! ironlark::state! {
//!     static ARRIVED: u32 = 0;
//! }
//!
//! async fn announce(_ctx: Context, player: Player) {
//!     ARRIVED.update(|n| n + 1);
//!     log::info!("{player} is number {}", ARRIVED.get());
//!     // This line does not wait. A signal gets no reply, thus there is no `.await`.
//!     if let Err(e) = (protocol::Latch { open: false }).send() {
//!         log::warn!("the door state did not reach the arrival: {e}");
//!     }
//! }
//!
//! let player = FakePlayer::new(SessionId::new(7), "Ada").into_player();
//! block_on(announce(context(Tick::new(54), Tick::new(54)), player));
//!
//! assert_eq!(ARRIVED.get(), 1);
//! let raised = take_signals();
//! // Examine the count first. A loop on an empty list does no checks, and the test does not find an error.
//! assert_eq!(raised.len(), 1);
//! assert_eq!(raised[0].name, "latch");
//! // `None` is all the players. A signal to one player has that player here.
//! assert_eq!(raised[0].to, None);
//! ```
//!
//! # The double does not answer one way
//!
//! Read this before trusting a green test. What a native verb answers is chosen
//! per verb, so one verb says nothing about the next and each page below states
//! its own. Five shapes exist.
//!
//! - **It refuses as the host refuses.** A raise or a request whose payload is
//!   over the host's byte cap answers [`TooLarge`](crate::ErrorKind::TooLarge)
//!   here with the same sentence a session gives, on every route. The host holds
//!   a second and smaller cap for a superseding raise, and the double applies
//!   that one to nothing.
//! - **It refuses because there is no world.** Every
//!   [`Entity`](crate::Entity) verb gives an error that tells that a world
//!   verb must have a session. [`ErrorKind::Other`](crate::ErrorKind::Other) is
//!   its type.
//! - **It gives the values of the test.** Each read of a
//!   [`Player`](crate::server::Player) reads [`set_players`], and a request
//!   reads [`set_response`].
//! - **It invents a plausible value.**
//!   [`map::spawn_points`](crate::server::map::spawn_points) yields one point
//!   at the origin, [`spatial`](crate::server::spatial) nothing touched,
//!   [`context`] an event id of zero, and name resolution an id for any string.
//! - **It records, or does nothing at all.** Raises reach [`take_signals`],
//!   requests [`take_requests`], playback [`take_plays`], placement
//!   [`take_spawn_commands`]; and
//!   [`ui::set_overlay_text`](crate::client::ui::set_overlay_text) has an empty
//!   body.
//!
//! The invented value and the silence are what let a test pass for the wrong
//! reason. A gamemode reading the spawn list gets one point, places everyone on
//! it and looks correct, while the round-robin the test was written to prove
//! never ran. So assert on what the handler *did*, which the drains carry,
//! rather than on what a verb told it.
//!
//! # What travels, and what only gets recorded
//!
//! In a session a raise really travels. Here it stops at a buffer: the two
//! raise verbs record and answer `Ok`, and the test hands the bytes on itself
//! with [`dispatch_signal`]. Raise, drain, deliver.
//!
//! A request ([`SendRequest`](crate::client::SendRequest)) is different,
//! because the code waits for its reply. The SDK records it, and then gives the
//! first reply of this list that it has:
//!
//! 1. The reply that the test set with [`set_response`].
//! 2. The reply of the function that the test gave to
//!    [`respond`](crate::protocol::RequestSpec::respond). Thus a test can
//!    examine the two halves of a mod together.
//! 3. An error, the same as in a session where no half replies.
//!
//! # What is not here
//!
//! No input dispatch, and none is needed: an author's hook is a plain
//! `async fn` the generated table reaches by [`HookId`](crate::HookId), so a
//! test calls it and runs it under [`block_on`]. No mock host either, and no
//! per-tick raise budget, so a mod a session would refuse for raising too much
//! raises freely here.
//!
//! Every buffer and the stated session are thread-local, so parallel test cases
//! cannot see each other's records.
mod content;
mod executor;
mod logs;
mod players;
mod plays;
mod requests;
mod signals;
mod spawns;

pub use content::{set_models, set_rig_specs};
pub(crate) use content::{stated_models, stated_rig_specs};
pub use executor::block_on;
pub use logs::{install_logger, take_logs};
pub use players::{FakePlayer, set_local_player, set_players};
pub use plays::take_plays;
pub use requests::{MadeRequest, set_response, take_requests};
pub use signals::{RaisedSignal, dispatch_signal, take_signals};
pub use spawns::{SpawnCommand, take_spawn_commands};

pub(crate) use logs::record_log;
pub(crate) use players::{given_local_player, given_player, given_players, gone};
pub(crate) use plays::record_play;
pub(crate) use requests::{configured_response, request};
pub(crate) use signals::signal;
pub(crate) use spawns::record_spawn_command;

use crate::context::Context;
use crate::error::{Error, Result, code};
use crate::ids::{EventId, Tick};

/// The host's own cap on one payload, mirrored so the double refuses the sizes
/// a session refuses.
const PAYLOAD_MAX: usize = 64 * 1024;

/// The host's cap, applied where the host applies it: whole, at the raise,
/// before anything is recorded.
fn refuse_over_cap(payload: &[u8]) -> Result<()> {
    if payload.len() > PAYLOAD_MAX {
        return Err(Error::new(
            code::TOO_LARGE,
            format!(
                "payload of {} bytes exceeds the {PAYLOAD_MAX}-byte cap",
                payload.len()
            ),
            Vec::new(),
        ));
    }
    Ok(())
}

/// Builds the event a test hands a handler, from the ticks it chooses.
///
/// A session mints one per event, and a handler reads it for when the event was
/// raised and what the clock says now. Natively nothing has happened, so a test
/// states what the handler should believe. The id is the same for every context
/// this makes, because nothing native distinguishes two events. A test that
/// needs distinct ids builds [`Context`] itself, whose fields are public.
///
/// [`Context::cause`] refuses on a context from here.
/// There is no event behind it, and a made-up answer would be worse than a
/// refusal.
///
/// It refuses with the kind [`Refused`](crate::ErrorKind::Refused), the same
/// kind as a session gives for an event that is not the one in flight. Read
/// [`Error::message`](crate::Error::message) for what happened.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::testing::context;
///
/// // `context(raised_at, now)`, in that sequence.
/// let context = context(Tick::new(54), Tick::new(70));
/// assert_eq!(context.now - context.raised_at, 16);
/// ```
pub fn context(raised_at: Tick, now: Tick) -> Context {
    Context {
        id: EventId::new(0),
        raised_at,
        now,
    }
}

/// The context a native call path carries: no event happened, so it names
/// none, and its question refuses.
pub(crate) fn detached() -> Context {
    Context {
        id: EventId::new(0),
        raised_at: Tick::new(0),
        now: Tick::new(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ErrorKind;
    use crate::protocol::{Clients, Keep, Order, SignalSpec, Transit};

    #[derive(Clone, PartialEq, prost::Message)]
    struct Moved {
        #[prost(bool, tag = "1")]
        open: bool,
    }

    impl SignalSpec for Moved {
        type Audience = Clients;
        const NAME: &'static str = "moved";
        const TRANSIT: Transit = Transit {
            keep: Keep::Newest,
            order: Order::InOrder,
        };
    }

    #[test]
    fn a_raise_or_a_request_over_the_cap_is_refused_whole_and_recorded_nowhere() {
        let over = vec![0u8; PAYLOAD_MAX + 1];
        for refused in [signal::<Moved>(None, &over), request("big", &over)] {
            assert_eq!(refused.map_err(|e| e.kind()), Err(ErrorKind::TooLarge));
        }
        assert!(
            take_signals().is_empty(),
            "a refused raise leaves no record"
        );
        assert!(
            take_requests().is_empty(),
            "a refused request leaves no record"
        );
    }
}

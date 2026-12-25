//! The client half of a mod: what a player sees and does.
//!
//! One instance of this half runs on every machine a participant plays on. It
//! renders, it reads that player's input, and it asks the mod's own server half
//! for anything that has to be true for everyone. It decides nothing. The
//! entities, the bodies players control and the world itself belong to
//! [`server`](crate::server) and are reached from there.
//!
//! A half is a component the host loads out of the mod's folder. The names it
//! may use are declared in `mod.toml` beside the crate, and the [`hooks!`] line
//! names the functions that the host enters.
//!
//! # Every hook opens with the event
//!
//! [`Context`](crate::Context) is the first argument of every hook and every
//! registered handler but `init`. It carries the event's id and the two ticks,
//! the one it was raised on and the one you are handling it on.
//!
//! The id names one delivery on this machine, not one exchange across the
//! network. A raise the server half made is a fresh event where it is
//! admitted here, so the id this half reads and the id the raising half held
//! are two different ids. What it is for is tying together everything one
//! handler says about the one thing it is handling.
//!
//! # What arrives, and in what order
//!
//! A signal carries an announcement, and a handler for one registers on the
//! payload type itself, with
//! [`observe`](crate::protocol::SignalSpec::observe). The line opens with the
//! signal's name, so a name is never spelled as a string and a type that
//! declares nothing is a compile error rather than a handler that silently
//! never fires.
//!
//! Both routes arrive that way. A raise on this machine's own client bus and a
//! raise crossing from the server realm reach this half through one export, so
//! there is one kind of registration and no second noun for the crossing case.
//! Every delivery carries the raiser's host-stamped [`SourceId`](crate::SourceId).
//!
//! An input edge is the other arrival, and it is not traffic. It enters an
//! author hook — a mod entry point declared in `mod.toml` with the rule that
//! invokes it, `default-bindings` naming the keys it answers by default. The
//! host owns the binding table and the player rebinds, so a hook is a name the
//! mod answers to rather than a key it chooses. A hook is a function that the
//! [`hooks!`] line names, not a registration.
//!
//! `on_tick` is the arrival that carries no name. The host hands it to a half
//! whose [`hooks!`] line names `on_tick`. A half that does not name it is never
//! entered for the step and never pays for it.
//!
//! Only the newest step is held. A half that fell behind is handed the current
//! tick, never the one it missed, and the seconds a replaced tick carried are
//! not added to it. A mod that is behind should look behind rather than have
//! its motion quietly reconstructed.
//!
//! The order is fixed. An arriving signal is taken first, then an input edge,
//! then the tick. A burst of traffic is drained before the step it belongs to,
//! and a tick held behind a run of other items is taken anyway rather than
//! starved, so a mod that drives motion from the step keeps moving while it
//! catches up.
//!
//! A message that this half sends is a method of the message.
//! `OpenRequest { force: 1 }.send().await` sends a request to the server half
//! of this mod and gives its reply ([`SendRequest`]). `Aimed { at }.send()`
//! sends a signal to the other client halves on this machine ([`SendSignal`]).
//!
//! # A half that shows a door and asks to open it
//!
//! It paints what the server half raises, and on the press of the key bound to
//! its own hook it asks the server half to open the door.
//! [`ui::set_overlay_text`] is this mod's line of the [`ui`], [`InputEdge`]
//! says which way the key moved, and
//! [`observe`](crate::protocol::SignalSpec::observe) on the payload type is
//! where the handler for the raise is registered.
//!
//! ```
//! use ironlark::client::prelude::*;
//!
//! mod protocol {
//! #   ironlark::declares!("doctest/mod.toml");
//! #   /*
//!     ironlark::declares!();
//! #   */
//! }
//! // `protocol` contains the types that the SDK makes from the `protocol.proto`
//! // file of the mod. The server half uses the same file:
//! //
//! // `message Latch { option (ironlark.signal) = CLIENTS; bool open = 1; }`
//! // `service Server { rpc Open(OpenRequest) returns (Latch); }`
//! // `message OpenRequest { uint32 force = 1; }`
//! //
//! // The lines above that the page does not show are that result. `SignalSpec`,
//! // `SendRequest`, `Context`, `SourceId`, `InputEdge` and `ui` come from the
//! // `prelude`.
//! use protocol::{Latch, OpenRequest};
//!
//! # ironlark::client::hooks!("doctest/mod.toml"; init, use_door);
//! # /*
//! ironlark::client::hooks!(init, use_door);
//! # */
//!
//! async fn init() {
//!     Latch::observe(shown);
//! }
//!
//! // The signal that the server half sent, as a `Latch` value. In `from`, the host
//! // writes the source of the signal. `Latch::observe` finds the signal from the
//! // type, thus you do not write its name.
//! async fn shown(_ctx: Context, _from: SourceId, latch: Latch) {
//!     ui::set_overlay_text(if latch.open { "door: open" } else { "door: shut" });
//! }
//!
//! // An input hook. The manifest declares it as `{ id = "use-door" }`. The hook gets
//! // the push and the release of the key. Thus a hook that acts only on the push
//! // must examine the edge.
//! async fn use_door(_ctx: Context, edge: InputEdge) {
//!     if edge != InputEdge::Pressed {
//!         return;
//!     }
//!     match (OpenRequest { force: 1 }).send().await {
//!         Ok(answer) => log::info!("the server says open = {}", answer.open),
//!         Err(e) => log::warn!("the door did not open: {e}"),
//!     }
//! }
//! ```
//!
//! # What is shared with the other half
//!
//! [`Error`](crate::Error), the `id` types, [`Vec3`](crate::Vec3) and
//! [`State`](crate::State) are in `ironlark`. They are the same in the two
//! halves. [`resolve`] and the reads of [`Player`] are also the same in the two
//! halves.
//! [`audio::play`] is here too and is the one verb whose meaning differs.
//! Called from this half, the machine running it hears the sound alone. The
//! same call from the server half is heard by every participant.

pub mod audio;
pub mod content;
pub(crate) mod half;
pub(crate) mod input;
mod player;
pub mod resolve;
mod send;
pub mod session;
pub mod ui;
pub mod world;

pub use crate::shared::user::User;
#[doc(hidden)]
pub use half::ClientMod;
pub use input::InputEdge;
pub use player::Player;
pub use send::{SendRequest, SendSignal};

/// The line that names the hook functions of a client half.
///
/// Write it one time in the half, below the `use` lines. Each name is a
/// function of the half: one hook of the contract below, or an input hook that
/// the manifest declares. The engine starts a hook only when this line names
/// it, and nothing else connects the half to the engine. One instance of the
/// half runs on every player's machine.
///
/// ```
/// use ironlark::client::prelude::*;
///
/// ironlark::client::hooks!(init);
///
/// // `init` starts one time on this client, before all other hooks. `log` is in
/// // the `[dependencies]` of the `Cargo.toml` of the mod.
/// async fn init() {
///     log::info!("doorbell: ready");
/// }
/// ```
///
/// A hook is a usual function, thus a test starts it directly.
///
/// The line writes the names of the hooks of the contract into the section
/// `ironlark-hooks` of the `.wasm` file of the half. The engine reads the
/// section when it loads the half, and no code of the mod operates for it.
///
/// # The hooks of the contract
///
/// ## `async fn init()`
///
/// Runs once on this machine when the half loads, before it is handed
/// anything. Hear the signals this half listens for with
/// [`observe`](crate::protocol::SignalSpec::observe) on each payload type
/// here.
///
/// The one hook with no context, for the same reason as the server half's.
/// A half with no `init` function does not write it in the list.
///
/// ## `async fn on_tick(ctx: Context, dt: f32)`
///
/// The step, with the seconds it covers.
///
/// One step is raised for both halves of every mod at once, so the client tick
/// carries the same step number and the same `dt` the server half is handed.
/// [`Context::raised_at`](crate::Context::raised_at) carries the step's
/// number. A half that does not name this hook in the list is never
/// woken for a step and never pays for one. A step missed under load is
/// replaced by the current one rather than accumulated, so `dt` covers the
/// step it arrived with and no more.
///
/// A client half is served its messages and its input edges before its tick, so
/// a burst of traffic is drained before the step it belongs to. A tick held
/// behind a long enough run of that traffic jumps the queue rather than being
/// starved.
///
/// # An input hook
///
/// An input hook is a function of the mod's own, with the inputs
/// `(ctx: Context, edge: InputEdge)`. The manifest declares it as a record of
/// `input-hooks` under `[declares.client]`, and the function name is its id
/// with `_` for `-` (refer to [`InputEdge`]). The numbers of the input hooks
/// come from the manifest, thus this line reads `mod.toml` from the folder of
/// the mod, one level above the half. In a half that is not one level below its
/// manifest, write the path of the manifest first: `hooks!("../../mod.toml"; init, use_door)`.
///
/// # A client half stays in its realm
///
/// The client realm is narrower than the server realm by the contract's
/// design. [`client`](crate::client) offers the [`ui`],
/// arriving signals, its own machine's raise, audio on this machine, the
/// players of the session and requests to the server half. It offers no
/// entities, no narrowed raise and no [`spatial`](crate::server::spatial),
/// because the host hands a client component none of them.
///
/// A client half may name a [`server`](crate::server) verb and the crate still
/// compiles. The component it produces then asks the host for something a
/// client component was never handed, and the host cannot bring it up. Keep a
/// client half inside [`client`](crate::client), and let the server half answer
/// for anything else.
///
/// # What refuses
///
/// Each refusal is a compile error.
///
/// - A name that is not a hook of the contract or an input hook of the
///   manifest. The message gives the name and the hooks.
/// - A name that is two times in the list.
/// - A hook function with inputs that are not the inputs of its hook. The
///   message is at the name in the list, and a note shows the function.
/// - A manifest that the SDK does not accept. The message is the message of
///   [`declares!`](crate::declares).
///
/// A hook function that the list does not name is a function that no code
/// uses. The compiler gives a warning for it, and `cargo clippy -- -D warnings`
/// makes the warning an error. An input hook that the manifest declares and the
/// list does not name gets no code, and its edges go nowhere.
pub use ironlark_macros::client_hooks as hooks;

/// One import for a client half.
///
/// It gives the items of a client half. Some of them are the [`hooks!`] line,
/// and the traits [`SendRequest`] and [`SendSignal`] that give a
/// message its method `send`. It also gives
/// [`SignalSpec`](crate::protocol::SignalSpec) with
/// [`observe`](crate::protocol::SignalSpec::observe), [`InputEdge`], and the
/// types of the two halves.
///
/// ```
/// use ironlark::client::prelude::*;
/// hooks!(init);
/// async fn init() {
///     log::info!("ready");
/// }
/// ```
///
/// A larger half keeps this one import. For example, a half starts `observe`
/// in `init` and shows each signal with [`ui::set_overlay_text`]. It plays a sound
/// with [`audio::play`], keeps a value in a [`State`](crate::State), and sends
/// requests to its server half. It does not add a second import.
///
/// # The items of a client half
///
/// An item that is not in this `prelude` is an item that a client half does not
/// use. A client half changes only the states of the body that its player
/// controls. [`Player`], [`Entity::state_row`](crate::Entity::state_row) and
/// [`world::enter_state_of_each`] do that. This
/// `prelude` does not have the server [`Player`](crate::server::Player),
/// [`SendSignalTo`](crate::server::SendSignalTo),
/// [`spatial`](crate::server::spatial) or a different entity verb.
///
/// Import one `prelude` in a file. Each of the two has a trait with the name
/// `SendSignal`. In a file that gets the two, the compiler tells at each `send`
/// that the name is not clear.
///
/// The compiler accepts `Entity::spawn` in a client half. But the host does not
/// load that client half, because the client half has no spawn operation of the
/// host.
///
/// Nothing here is a verb, so nothing here refuses.
pub mod prelude {
    pub use super::{InputEdge, Player, SendRequest, SendSignal, User, hooks};
    pub use super::{audio, content, resolve, session, ui, world};
    pub use crate::entity_states::{Ground, Landing, StateMove, StateRow, Travel};
    pub use crate::protocol::SignalSpec;
    pub use crate::server::{Field, Value};
    pub use crate::{
        Cause, ComponentFields, ComponentId, Context, DeclaredComponent, DeclaredField, Entity,
        Error, ErrorKind, EventId, FieldId, FieldType, Model, ModelId, ProfileId, Quat, Refusal,
        Result, Rgba, RigSpec, RigSpecId, SessionId, SoundBus, SoundId, SourceId, State, Tick,
        UserId, Vec3, engine, state,
    };
}

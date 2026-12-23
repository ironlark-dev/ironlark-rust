//! The server half of a mod: the authority over one session.
//!
//! One instance runs on the machine hosting the session. It spawns entities,
//! owns their component rows, answers the client half's calls and publishes
//! facts other mods subscribe to. A client half renders and reads input. Where
//! the two disagree, this half is right.
//!
//! Open a server half with the prelude, and name its hook functions with
//! [`hooks!`]:
//!
//! ```
//! // The `prelude` is the only import. `Context` and `Player` come from it.
//! use ironlark::server::prelude::*;
//!
//! ironlark::server::hooks!(on_join);
//!
//! async fn on_join(_ctx: Context, player: Player) {
//!     log::info!("{player} arrived");
//! }
//! ```
//!
//! Write only the hooks that the mod answers to. A hook returns nothing, so what
//! to do about a refused verb is decided where the verb was called.
//!
//! # The list of hooks
//!
//! The engine starts a hook only when the [`hooks!`] line names it. The line
//! writes the list into the `.wasm` file of the half, and the engine reads the
//! list from that file when it loads the half. The manifest does not have the
//! list. [`hooks!`] tells each hook, when the engine starts it, and its inputs.
//!
//! # Every hook opens with the event
//!
//! [`Context`](crate::Context) is the first argument of every hook but
//! `init`. It carries the event's id, the tick the event was
//! raised on and the tick the handler runs on, and it answers
//! [`cause`](crate::Context::cause) about the event. It is `Copy` and borrows nothing, so pass it into a helper
//! freely.
//!
//! # The players
//!
//! A [`Player`] and an [`Entity`](crate::Entity) stay correct for the full time
//! that they are in the session. A mod can keep the two in a
//! [`State`](crate::State) value. [`session::players`] gives each player in
//! the session, and [`session::player_by_session_id`] gives the player of a
//! [`SessionId`](crate::SessionId) that a message keeps.
//!
//! ```
//! // `Player` and `Context` come from the `prelude`. The code writes the
//! // full path `ironlark::state!`, thus you can see where it comes from.
//! use ironlark::server::prelude::*;
//!
//! ironlark::state! {
//!     static TEAM: Vec<Player> = Vec::new();
//! }
//!
//! ironlark::server::hooks!(on_join);
//!
//! async fn on_join(_ctx: Context, player: Player) {
//!     // The `Player` stays correct after this hook, until the player goes out.
//!     TEAM.with_borrow_mut(|team| team.push(player));
//! }
//! ```
//!
//! A kept body or a kept `Player` is not a permission. The permission of a
//! write on a body comes from the acts of its player, and it stops a short time
//! after each act. Refer to [`Entity`](crate::Entity).
//!
//! # A message to the other mods and to the clients
//!
//! The send is a method of the message. `Pressed { target }.send()?` sends the
//! signal to each half that started `observe` for it: the server halves of
//! other mods, or the client halves of all players. The declaration of the
//! signal tells which.
//! `Value { value }.send_to(player)?` sends a signal to the client of one
//! player. The two methods come from [`SendSignal`] and [`SendSignalTo`], which
//! the `prelude` gives. A signal has no reply.
//!
//! # Where a handler for a declared name is registered
//!
//! On the payload type. A request the mod declared is answered with
//! [`respond`](crate::protocol::RequestSpec::respond), a raised signal is heard
//! with [`observe`](crate::protocol::SignalSpec::observe), and both are methods
//! on the type the schema generated:
//!
//! ```
//! use ironlark::server::prelude::*;
//!
//! mod protocol {
//! #   ironlark::declares!("doctest/mod.toml");
//! #   /*
//!     ironlark::declares!();
//! #   */
//! }
//! // `RequestSpec` and `SignalSpec` come from the `prelude`. They give the two
//! // verbs to the types.
//! use protocol::{Latch, Opened, OpenRequest};
//!
//! ironlark::server::hooks!(init);
//!
//! async fn init() {
//!     OpenRequest::respond(open); // the one handler with a caller waiting
//!     Opened::observe(noticed);   // an announcement, answering nothing
//! }
//!
//! async fn open(_ctx: Context, _caller: Player, ask: OpenRequest) -> Result<Latch, Refusal> {
//!     Ok(Latch { open: ask.force > 0 })
//! }
//!
//! async fn noticed(_ctx: Context, _from: SourceId, fact: Opened) {
//!     log::info!("another server half says {} opened", fact.name);
//! }
//! ```
//!
//! The line opens with the name, there is no table to build and nothing to
//! install, so a registration that was written cannot fail to take effect.
//! Declared traffic does not add hooks: teaching a mod one more
//! request adds one line, not a hook. `init` is the usual
//! place to write those lines and it is not the only legal one — each page says
//! what a later registration and a second one for the same name do.

pub mod audio;
pub mod content;
pub(crate) mod entity;
pub(crate) mod events;
pub mod gamemode;
pub(crate) mod half;
pub mod map;
pub(crate) mod player;
pub mod resolve;
mod send;
pub mod session;
pub(crate) mod shape;
pub mod spatial;
pub mod world;

pub use crate::shared::user::User;
pub use entity::{
    AnimationPlay, AtEnd, BodyModels, ComponentWriteById, Facing, Field, Ground, InStates,
    InStatesRead, Landing, PlayedAnimation, ShownModel, Spawn, SpawnPoint, StateMove, StateRow,
    StateRowRead, Travel, Value,
};
pub use events::{ContactEdge, LeaveReason};
#[doc(hidden)]
pub use half::ServerMod;
pub use player::Player;
pub use send::{SendSignal, SendSignalTo};
pub use shape::Shape;

/// The line that names the hook functions of a server half.
///
/// Write it one time in the half, below the `use` lines. Each name is a
/// function of the half with the name and the inputs of one hook below. The
/// engine starts a hook only when this line names it, and nothing else connects
/// the half to the engine.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// ironlark::server::hooks!(init, on_join);
///
/// async fn init() {
///     log::info!("door: ready");
/// }
///
/// async fn on_join(_ctx: Context, player: Player) {
///     log::info!("{player} arrived");
/// }
/// ```
///
/// A hook is a usual function, thus a test starts it directly.
///
/// The line writes the names into the section `ironlark-hooks` of the `.wasm`
/// file of the half. The engine reads the section when it loads the half, and
/// no code of the mod operates for it. A half with no such section does not
/// load, and the message gives the file.
///
/// # The event comes first
///
/// Every hook but `init` opens with a [`Context`](crate::Context) carrying the
/// event's id, the tick it was raised on and the tick the handler is running
/// on. `init` is the exception because no event occurs before it.
///
/// # A hook returns nothing
///
/// A hook has no caller, so an error it produced would have nowhere to go, and
/// `?` therefore has no place in a hook body. The verbs that can refuse answer a
/// [`Result`](crate::Result) at the call site, and what a refusal means is the
/// mod's decision taken there. Match on it, say what happened, and continue or
/// stop:
///
/// ```
/// use ironlark::server::prelude::*;
///
/// ironlark::server::hooks!(on_join);
///
/// async fn on_join(_ctx: Context, player: Player) {
///     // `body()` reads from the host when the mod starts it. Thus it can give an error.
///     match player.body().await {
///         Ok(_) => log::info!("{player} arrived already holding a body"),
///         Err(e) => log::info!("{player} arrived with no body yet: {e}"),
///     }
/// }
/// ```
///
/// # The hooks
///
/// ## `async fn init()`
///
/// Runs once when this half loads, before it is handed any event. Answer
/// the mod's requests with
/// [`respond`](crate::protocol::RequestSpec::respond) and hear its signals
/// with [`observe`](crate::protocol::SignalSpec::observe) here, and spawn
/// whatever content the mod places.
///
/// The one hook with no context, because nothing has happened yet and there
/// is no event to describe. A half with no `init` function does not write it
/// in the list.
///
/// ## `async fn on_join(ctx: Context, player: Player)`
///
/// A participant joined the session.
///
/// Admitted only when the list names this hook or `on_leave`. One name
/// covers the pair, because a leave may cancel a join the mod has not yet been
/// handed and a pair must stay a pair.
///
/// ## `async fn on_leave(ctx: Context, player: Player, reason: LeaveReason)`
///
/// A player went out of the session.
///
/// The same name as for `on_join` starts it.
/// [`Context::cause`](crate::Context::cause) tells who caused it. At this
/// time it is always [`Cause::Engine`](crate::Cause::Engine), because the
/// host sees only that the connection stopped. [`LeaveReason`] tells why.
///
/// ## `async fn on_tick(ctx: Context, dt: f32)`
///
/// The step, with the seconds it covers.
///
/// [`Context::raised_at`](crate::Context::raised_at) carries the step's
/// number. A half that does not name this hook in the list is never
/// woken for a step and never pays for one. A step missed under load is
/// replaced by the current one, and the seconds do not add up. Thus `dt` is the
/// time of that step only.
///
/// ## `async fn on_interact(ctx: Context, player: Player, entity: Entity, hit_point: Vec3, distance: f32)`
///
/// A participant pressed something this mod owns.
///
/// Arrives when the list names it and an archetype of this mod's declares
/// `interact = true`. `entity` is the [`Entity`](crate::Entity) it used,
/// `hit_point` is where the aim met it, and `distance` is how far the
/// presser stood. An entity gone before the handler runs answers
/// [`Gone`](crate::ErrorKind::Gone) to the first verb called on it.
///
/// ## `async fn on_contact(ctx: Context, entity: Entity, other: PhysicsObject, point: Vec3, edge: ContactEdge)`
///
/// Two things started or stopped touching.
///
/// Arrives when the list names it and an archetype of this mod's declares
/// `contact = true`. `entity` is this mod's [`Entity`](crate::Entity)
/// that was touched, [`PhysicsObject`](crate::PhysicsObject) says what touched
/// it, and [`ContactEdge`] says which side of the touch this is.
///
/// ## `async fn on_control_changed(ctx: Context, player: Player, previous: Option<Entity>, current: Option<Entity>)`
///
/// What a participant controls changed.
///
/// `player` is the participant. `previous` is the [`Entity`](crate::Entity)
/// they controlled before the change and `current` the one they control after
/// it, each `None` where there was nothing: a first bind arrives with no
/// `previous`, a release with no `current`, and a participant moved from
/// one body to another arrives once, with both. A participant whose body was
/// bound to somebody else arrives too, released, with no `current`.
///
/// [`Context::cause`](crate::Context::cause) answers who made the change.
/// [`Cause::Mod`](crate::Cause::Mod) is the mod whose
/// [`Player::control`], [`release`](Player::release) or
/// [`despawn`](crate::Entity::despawn) did it, and
/// [`Cause::Engine`](crate::Cause::Engine) is the host: its own default
/// spawn, a participant leaving, a mod's entities going with it when that
/// mod stops.
///
/// Each mod that names this hook in the list gets each change. The
/// change occurred before the hook starts, and the hook cannot stop it.
///
/// ```
/// // `Context`, `Player`, `Entity` and `Cause` come from the `prelude`.
/// use ironlark::server::prelude::*;
///
/// ironlark::server::hooks!(on_control_changed);
///
/// async fn on_control_changed(
///     ctx: Context,
///     player: Player,
///     previous: Option<Entity>,
///     current: Option<Entity>,
/// ) {
///     let by = match ctx.cause() {
///         Ok(Some(Cause::Engine)) => "the host",
///         Ok(Some(Cause::Mod(_))) => "a mod",
///         Ok(_) => "somebody else",
///         Err(e) => {
///             log::warn!("who moved {player} is unknown: {e}");
///             return;
///         }
///     };
///     match (previous, current) {
///         (_, Some(_)) => log::info!("{by} put {player} in a body"),
///         (Some(_), None) => log::info!("{by} took {player} out of their body"),
///         (None, None) => {}
///     }
/// }
/// ```
///
/// # What has no hook
///
/// Anything that arrives under a declared name. A request a client half asked
/// and a signal another mod raised are both routed by name, and each registers
/// on its own payload type, with
/// [`respond`](crate::protocol::RequestSpec::respond) and
/// [`observe`](crate::protocol::SignalSpec::observe), inside `init` instead.
/// That is why teaching a mod one more request adds a line to `init` rather than
/// a hook here.
///
/// # What refuses
///
/// Each refusal is a compile error.
///
/// - A name that is not a hook above. The message gives the name and the
///   hooks.
/// - A name that is two times in the list.
/// - A hook function with inputs that are not the inputs above. The message
///   is at the name in the list, and a note shows the function.
///
/// A hook function that the list does not name is a function that no code
/// uses. The compiler gives a warning for it, and `cargo clippy -- -D warnings`
/// makes the warning an error.
pub use ironlark_macros::server_hooks as hooks;

/// One import for a server half.
///
/// Everything the authority writes against, under one glob. That is the
/// [`hooks!`] line, the verbs, the values the hooks hand over, the two
/// declaration traits that put [`observe`](crate::protocol::SignalSpec::observe)
/// and [`respond`](crate::protocol::RequestSpec::respond) on a payload type,
/// the verb modules, and the root types that belong to no realm at all. A
/// server half's first line is this and its second line is its own business.
///
/// ```
/// use ironlark::server::prelude::*;
/// hooks!(on_join);
/// async fn on_join(_ctx: Context, player: Player) {
///     log::info!("{player} arrived");
/// }
/// ```
///
/// A mod keeps this one import when it becomes larger. For example, a mod can
/// keep [`SessionId`](crate::SessionId) values in a [`State`](crate::State),
/// read a [`Cause`](crate::Cause) and send signals with [`SendSignal::send`].
/// It does not add a second import.
///
/// # The items of a server half
///
/// The `prelude` of each half gives the items that the half can use. An item
/// that is not in this `prelude` is an item that a server half does not use.
/// [`SendRequest`](crate::client::SendRequest) and
/// [`ui`](crate::client::ui) are not here, because the server half has
/// no half above it and no screen. The client `prelude` does not have the
/// entity verbs and [`SendSignalTo`], because a client half does not change the
/// world.
///
/// Import one `prelude` in a file. Each of the two has a trait with the name
/// `SendSignal`. In a file that gets the two, the compiler tells at each `send`
/// that the name is not clear.
///
/// The compiler accepts `ironlark::client::SendRequest` in a server half. But
/// the host does not load that server half, because the server half has no
/// request operation of the host.
///
/// The glob costs nothing at run time. It is a list of names, and what each one
/// does is that name's own page.
pub mod prelude {
    pub use super::hooks;
    pub use super::{
        AtEnd, BodyModels, ContactEdge, Facing, Field, Ground, InStates, Landing, LeaveReason,
        PlayedAnimation, Player, SendSignal, SendSignalTo, Shape, ShownModel, SpawnPoint,
        StateMove, StateRow, Travel, User, Value,
    };
    pub use super::{audio, content, gamemode, map, resolve, session, spatial, world};
    pub use crate::protocol::{RequestSpec, SignalSpec};
    pub use crate::{
        AnimationId, ArchetypeId, Cause, ComponentFields, ComponentId, Context, DeclaredComponent,
        DeclaredField, Entity, Error, ErrorKind, EventId, FieldId, FieldType, Model, ModelId,
        PhysicsObject, ProfileId, Quat, Refusal, Result, Rgba, RigSpec, RigSpecId, SessionId,
        SoundBus, SoundId, SourceId, State, StateId, StateMachineId, Tick, UserId, Vec3, engine,
        state,
    };
}

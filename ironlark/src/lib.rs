//! Write Ironlark mods in Rust. One crate serves both halves of a mod, the
//! names a mod declares become items the compiler checks, and the handlers
//! run under `cargo test` with no game present.
//!
//! A mod is the unit the game installs, enables and loads, and it has up to
//! two halves. The **server half** runs once per session on the machine
//! hosting it and holds authority over the world. The **client half** runs on
//! every player's machine and owns what that player sees and does. Each half
//! is a set of hook functions and a WebAssembly component of its own,
//! installed beside the manifest as `<mod>_server.wasm` and
//! `<mod>_client.wasm`. The surface each half may touch is a module of this
//! crate, [`server`] or [`client`].
//!
//! # Getting started
//!
//! [`server::prelude`] is the one import a server half needs. It carries
//! [`Context`], the event a hook is handling, and [`Player`](server::Player),
//! the handle standing for a participant. [`server::hooks!`] names the hook
//! functions of the half. `log` is the mod crate's own dependency, bridged to
//! the host so a line lands in the session log attributed to the mod's id.
//!
//! ```
//! // This line imports `Context` and `Player`.
//! use ironlark::server::prelude::*;
//!
//! // The hooks of this half. A half writes only the hooks that it uses.
//! ironlark::server::hooks!(on_join);
//!
//! async fn on_join(_ctx: Context, player: Player) {
//!     log::info!("{player} arrived");
//! }
//! ```
//!
//! That is a whole server half, and a mod with nothing to draw needs no
//! other. `cargo build --target wasm32-wasip2` produces the component, and
//! `cargo test` runs those same handlers natively against [`testing`].
//!
//! # Where to look next
//!
//! - [`server`] — the authority. Entities, control, the raise and its
//!   narrowed form, answering requests, [`spatial`](crate::server::spatial). Gameplay starts here.
//! - [`client`] — one player's machine. Arriving signals, requests to the
//!   server half, the [`ui`](client::ui), and the step, which reaches this half when its
//!   [`client::hooks!`] line names `on_tick`.
//! - [`Context`] — the event a hook is handling. Its id, the tick it was
//!   raised on, the tick the handler runs on, and what else the host answers
//!   about it.
//! - [`state!`](macro@crate::state) and [`State`] — the one door to what a
//!   mod remembers between events, and the cell it declares.
//! - [`protocol`](mod@protocol) — the traits a declaration arrives as, and
//!   where a handler for a declared name is registered. A mod's own
//!   `protocol.proto` declares what it announces and what it answers, ON the
//!   payload types, and the generated types carry
//!   [`SignalSpec`](protocol::SignalSpec) or
//!   [`RequestSpec`](protocol::RequestSpec) — which is what puts
//!   [`observe`](protocol::SignalSpec::observe) and
//!   [`respond`](protocol::RequestSpec::respond) on the type itself, so
//!   `Latch::observe(shown)` is the whole registration. The convention is one
//!   `mod protocol { ironlark::declares!(); }` in each half, so the names minted
//!   from the manifest read `protocol::sound::Slam` and
//!   `protocol::archetype::Door`.
//! - [`prost`] and [`prost_types`] — the encoder the generated types ride, so
//!   a mod's `Cargo.toml` names `ironlark` and nothing else.
//! - [`server::hooks!`], [`client::hooks!`], [`declares!`] and
//!   [`state!`](macro@crate::state) — the macros. The hook functions of each
//!   half, the names of the manifest and of `protocol.proto`, and the state
//!   cells. The prelude of a half carries its `hooks!`, so a mod may name it
//!   bare.
//! - [`testing`] — the doubles that let `cargo test` drive handlers with no
//!   host present.
//! - [`Error`], [`Refusal`], [`ErrorKind`] — how a refusal reaches a mod, and
//!   how a mod refuses a caller.
//!
//! # How the surface is arranged
//!
//! One rule, no exceptions. **A module is for verbs, the root is for data,
//! and the realm is always the first level.** The root holds what has no
//! realm — errors, math, ids, [`SoundBus`], [`Context`], [`State`].
//! [`server`] and [`client`] hold everything a mod can do and every type
//! bound to one side. Inside a realm a module exists only where verbs have no
//! object of their own, as [`audio`](server::audio),
//! [`resolve`](server::resolve) and [`ui`](client::ui) do. Each realm carries
//! a prelude, and it is the one import a mod needs.
//!
//! # The two rules a mod is written against
//!
//! **Every hook but `init` opens with the event it is handling.** That
//! [`Context`] is where the ticks live and where anything else about the
//! event is asked for, so a hook never has to grow a parameter again. It is
//! `Copy` and holds no borrow, so pass it down freely.
//!
//! **A player and an entity stay correct while they are in the session.**
//! A mod can keep a [`Player`](server::Player) and an [`Entity`] in a
//! [`State`] value. After the player goes out of the session, or the entity
//! goes out of the world, each read gives [`Gone`](ErrorKind::Gone).
//!
//! **The number, the name and the account of a player are in the `Player`.**
//! The fields [`session_id`](server::Player::session_id),
//! [`name`](server::Player::name) and [`user`](server::Player::user) are not
//! an operation in the host and give no error.
//! [`body`](server::Player::body) and [`profile`](server::Player::profile) are
//! each one operation in the host, thus they are `async` and give a
//! [`Result`].
//!
//! # What refuses
//!
//! A hook returns nothing, so a refusal has nowhere to be thrown and `?` has
//! no place in a hook body. The verbs that can refuse answer a [`Result`] at
//! the call site, and the mod decides there what the refusal means. Match on
//! it, say what happened, and continue or stop. A refusal carries the host's
//! own message naming what happened, so a mod that logs it says more than that
//! something failed. Whether the host also wrote a line of its own is the
//! host's business and not a mod's to count on.
//!
//! # What is not built
//!
//! [`Player::profile`](server::Player::profile) gives `None` for each player.
//! Write the `Some` branch too.

#![deny(missing_docs)]

// The generated code names `ironlark::`, and the doctest fixtures compile
// inside this crate, which cannot otherwise name itself by its package name.
extern crate self as ironlark;

pub mod client;
mod context;
#[cfg(test)]
mod counted_alloc;
mod declared_component;
pub mod engine;
pub mod entity_states;
mod error;
mod hook_function;
mod host;
mod ids;
mod math;
pub mod protocol;
pub mod server;
mod shared;
mod state;
#[cfg(not(target_arch = "wasm32"))]
pub mod testing;

// The exported macros and the schema generator name `ironlark::bindings`;
// this re-export is that path, so the module's file lives under host/.
#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub use host::bindings;

pub use context::{Cause, Context};
pub use declared_component::{ComponentFields, DeclaredComponent, DeclaredField, FieldType};
pub use error::{Error, ErrorKind, Refusal, Result};
#[doc(hidden)]
pub use hook_function::HookFunction;
pub use host::operation::HostOperation;
pub use ids::{
    AnimationId, ArchetypeId, ComponentId, EventId, FieldId, HookId, ModelId, ProfileId, RigSpecId,
    SessionId, SoundId, SourceId, StateId, StateMachineId, Tick, UserId,
};
pub use math::{Quat, Rgba, Vec3};
pub use server::entity::Entity;
pub use server::events::PhysicsObject;
pub use shared::audio::SoundBus;
pub use shared::content::{Model, RigSpec};
pub use state::State;

/// Reads the manifest and the `protocol.proto` of the mod, and makes an item for
/// each name that they declare. A component declared in code is a block in it.
///
/// ```
/// use ironlark::server::prelude::*;
/// mod protocol {
///     ironlark::declares! {
/// #       "doctest/mod.toml";
///         component magazine { size: f32 = 30.0, rounds: f32 = 30.0 }
///     }
/// }
/// use protocol::magazine;
///
/// // Remove one from `magazine::Rounds` of `rifle`. Give the number that stays.
/// async fn shoot(rifle: Entity) -> Result<f32> {
///     let rounds = rifle.field(magazine::Rounds).await?;
///     rifle.set_field(magazine::Rounds, rounds - 1.0).await?;
///     Ok(rounds - 1.0)
/// }
/// ```
pub use ironlark_macros::declares;

/// The protobuf encoder every payload type rides, re-exported so a mod's
/// `Cargo.toml` names no encoder of its own.
///
/// A mod's payload types are generated from its `protocol.proto` and the
/// generated code reaches prost through this path, which is why a mod depends
/// on `ironlark` and nothing else. An author writes `ironlark::prost` only when
/// hand-writing a type the schema did not generate — rare, and the reason it is
/// public rather than hidden.
///
/// ```
/// // The verbs of the SDK accept only types with this trait. The mod gets it through
/// // this `pub use`, and it does not add `prost` to its `Cargo.toml`.
/// use ironlark::prost::Message;
///
/// #[derive(Clone, PartialEq, ironlark::prost::Message)]
/// #[prost(prost_path = "ironlark::prost")]
/// pub struct Latch {
///     #[prost(bool, tag = "1")]
///     pub open: bool,
/// }
///
/// // It writes the data one time, into a `Vec` with the correct length. The `encode` of the SDK does the same.
/// let bytes = Latch { open: true }.encode_to_vec();
/// assert_eq!(bytes.len(), Latch { open: true }.encoded_len());
/// ```
///
/// # Nothing refuses
///
/// It is a re-export. Encoding a message cannot fail; decoding answers a
/// `Result`, and the SDK's own decodes turn that into an
/// [`Error`] or a [`Refusal`] at the verb that did the decoding.
pub use prost;

/// The protobuf well-known types, re-exported for the same reason
/// [`prost`] is.
///
/// A schema importing `google/protobuf/timestamp.proto` or any other
/// well-known type generates code naming this path. A mod that imports none
/// never mentions it, and no mod ever adds the dependency itself.
///
/// ```
/// // A schema gets this type through the import `google/protobuf/timestamp.proto`. No other part of the SDK
/// // gives a mod one of these values.
/// let epoch = ironlark::prost_types::Timestamp { seconds: 0, nanos: 0 };
/// assert_eq!(epoch.seconds, 0);
/// ```
///
/// # Nothing refuses
///
/// It is a re-export of plain types.
pub use prost_types;

/// Two `declares!` lines in one `mod` do not compile.
///
/// ```compile_fail,E0428
/// mod protocol {
///     ironlark::declares!("doctest/mod.toml");
///     ironlark::declares!("doctest/mod.toml");
/// }
/// ```
#[cfg(doctest)]
struct DeclaresTwoTimesInOneMod;

/// A hook function with inputs that are not the inputs of its hook does not compile.
///
/// ```compile_fail,E0593
/// use ironlark::server::prelude::*;
/// ironlark::server::hooks!(on_join);
/// async fn on_join(player: Player) {
///     log::info!("{player}");
/// }
/// ```
#[cfg(doctest)]
struct HookWithIncorrectInputs;

/// Compiles the repository README's examples as doctests, so the page a
/// newcomer reads first cannot drift from the crate it describes.
#[doc = include_str!("../../README.md")]
#[cfg(doctest)]
struct ReadmeIsChecked;

#[doc(hidden)]
#[macro_export]
macro_rules! export_server {
    ($ty:ident) => {
        #[cfg(target_arch = "wasm32")]
        $crate::bindings::server::export_server_world!($ty with_types_in $crate::bindings::server);
        #[cfg(not(target_arch = "wasm32"))]
        const _: () = {
            let _ = <$ty as $crate::server::ServerMod>::init;
        };
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! export_client {
    ($ty:ident) => {
        #[cfg(target_arch = "wasm32")]
        $crate::bindings::client::export_client_world!($ty with_types_in $crate::bindings::client);
        #[cfg(not(target_arch = "wasm32"))]
        const _: () = {
            let _ = <$ty as $crate::client::ClientMod>::init;
        };
    };
}

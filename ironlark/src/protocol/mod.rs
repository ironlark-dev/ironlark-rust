//! What a mod declares, as the traits its schema reaches Rust through.
//!
//! A mod states what it announces and what it answers in one file beside the
//! manifest, `protocol.proto`. That file is a protobuf schema: it defines the
//! payload types, and it declares them through options and a `service` block
//! written on those same types. [`declares!`](crate::declares) compiles
//! it while the crate compiles, generates the payload types, and implements one
//! of the traits here on each declared type. A declaration is never written
//! twice, and the value at a call site IS the declaration.
//!
//! Two acts, two traits. [`SignalSpec`] is an announcement: whoever subscribed
//! to its name hears it, the raiser included, and nobody answers.
//! [`RequestSpec`] is the addressed act, one awaited answer from the half whose
//! `service` block declares it. [`Audience`] and [`Transit`] are what a signal
//! declaration states, and [`SoundSpec`] is the third trait here, declaring no
//! traffic at all because a sound is a file the manifest names.
//!
//! # One file, both halves
//!
//! A door mod's `protocol.proto` sits beside `mod.toml`, one directory above
//! the two crates that are its halves, and both compile against it.
//!
//! ```proto
//! syntax = "proto3";
//! package mods.acme_door;
//! import "ironlark/options.proto";
//!
//! // A signal. One `option` line tells which mods get it. `CLIENTS` goes from the
//! // server to all clients. `SERVER_MODS` is the zero value, and it stays on the
//! // server.
//! message Latch {
//!   option (ironlark.signal) = CLIENTS;
//!   bool open = 1;
//! }
//!
//! // A request is a usual `service` block. Its name tells which half replies. `protoc` makes sure that the two types in it are in the schema.
//! service Server {
//!   rpc Open(OpenRequest) returns (Latch);
//! }
//!
//! message OpenRequest { uint32 force = 1; }
//! ```
//!
//! Out come the payload types under [`prost`]'s encoding —
//! `Latch`, `OpenRequest` — with [`SignalSpec`] on `Latch` and [`RequestSpec`]
//! on `OpenRequest`. The declaration rides on the type that travels, so the
//! value an author constructs is what every verb reads it off.
//!
//! A declared name is the proto name in the manifest charset: `Latch` declares
//! `latch`, `PlayerPositions` would declare `player-positions`, and `rpc Open`
//! declares `open`. A message carrying no option and named by no `rpc` is a
//! plain type, so helpers and imported types declare nothing.
//!
//! # What the halves then write
//!
//! No code writes the name of a declaration as a text. Each function of a
//! message is a method or a function of its type:
//!
//! - The method `send` sends a signal from the two halves
//!   ([`server::SendSignal`](crate::server::SendSignal),
//!   [`client::SendSignal`](crate::client::SendSignal)), and `send_to` sends it
//!   to one player ([`SendSignalTo`](crate::server::SendSignalTo)).
//! - [`SignalSpec::observe`] starts a function for each signal that comes.
//! - The method `send` of a request sends it from the client half, and its
//!   `.await` gives the reply ([`SendRequest`](crate::client::SendRequest)).
//! - [`RequestSpec::respond`] gives the reply in the server half.
//!
//! ```
//! use ironlark::server::prelude::*;
//! # mod protocol { ironlark::declares!("doctest/mod.toml"); }
//! // In your mod, write `mod protocol { ironlark::declares!(); }` in each half.
//! // `SendSignal`, `Context` and `Player` come from the `prelude`.
//!
//! ironlark::server::hooks!(on_join);
//!
//! async fn on_join(_ctx: Context, _player: Player) {
//!     // `send` reads the declaration from the type of the message. Thus you do
//!     // not write a name here.
//!     if let Err(e) = (protocol::Latch { open: false }).send() {
//!         log::warn!("the joiner was not told the door is shut: {e}");
//!     }
//! }
//! ```
//!
//! # What the session checks
//!
//! The compiler checks this crate against its own schema; the session checks
//! the schema that shipped. The host reads the schema of each enabled mod before a
//! mod starts, and gives a number to each name. The SDK gets that number at the first
//! use of a type. A bare name is
//! the caller's own declaration, a name carrying `:` is another mod's, reached
//! by importing that mod's schema. Anything the session does not carry refuses
//! with [`NotDeclared`](crate::ErrorKind::NotDeclared), naming which
//! schema to check, at the first use rather than going quiet. Names are owned
//! per mod, so two authors may both declare a `latch`.
//!
//! # Nothing refuses
//!
//! This module holds declarations, not verbs. Every refusal named on these
//! pages happens at the verb that read the declaration, and each verb's page
//! says which.

mod animation;
mod archetype;
mod audience;
mod entity;
mod model;
mod payload;
pub(crate) mod request;
pub(crate) mod resolved;
mod session_id;
pub(crate) mod signal;
mod sound;
mod state_machine;
mod transit;

pub use crate::declared_component::{field_ids_once, resolve_component_once, resolve_field_once};
pub use crate::server::entity::WriteInput;
pub use animation::{Animation, resolve_animation_once};
pub use archetype::{ArchetypeSource, SpawnableArchetype, resolve_archetype_once};
pub use audience::{
    Audience, ClientMods, Clients, SentByClient, SentByServer, SentToOnePlayer, ServerMods,
};
pub use model::{ModelSource, ShowableModel, is_model, resolve_model_once};
pub use request::RequestSpec;
pub use signal::SignalSpec;
pub use sound::{PlayableSound, SoundSource, SoundSpec, resolve_sound_once, unrouted_hook};
pub use state_machine::{
    MachineState, ResolvedStates, StateMachine, StateSource, resolve_states_once, state_at,
    variant_of,
};
pub use transit::{Keep, Order, Transit};

pub(crate) use payload::{decode, decode_refusing, encode, send_encoded};

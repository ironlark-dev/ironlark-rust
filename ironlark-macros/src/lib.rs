//! Procedural macros for the `ironlark` crate: `declares!` and the two `hooks!`.
//!
//! The `ironlark` crate exports them, and a mod uses them from there:
//! `ironlark::declares!`, `ironlark::server::hooks!` and
//! `ironlark::client::hooks!`. What they generate names `ironlark` paths, so this
//! crate is never a mod's dependency on its own.

mod blocks;
mod code_blocks;
mod code_section;
mod component_blocks;
mod component_rules;
mod declares;
mod hooks;
mod manifest;
mod protocol;
mod state_machine_blocks;

use proc_macro::TokenStream;

/// Mints one item per sound and per archetype a mod's manifest declares.
///
/// Those two are the declarations the manifest holds everything about. A sound
/// is a file and an archetype is a row of manifest fields, so neither carries a
/// payload type and nothing about either has to be written in Rust: the macro
/// reads `mod.toml` while the crate compiles and mints one zero-sized item per
/// declared name, into a module named for its kind. Only this macro makes such
/// a name. Thus a name shows that the mod declares it, in its manifest or in a
/// block of `declares!`.
///
/// # The two files, side by side
///
/// A door mod ships one sound, the file `slam.wav` inside the mod, and
/// publishes one archetype:
///
/// ```toml
/// [mod]
/// version = "0.1.0"
///
/// [[declares.sound]]
/// id = "slam"
/// file.path = "slam.wav"
///
/// [[declares.model]]
/// id = "door"
/// file.path = "door.glb"
///
/// [[declares.archetype]]
/// id = "door"
/// model = "door"
/// ```
///
/// One line in each half reads it:
///
/// ```ignore
/// mod protocol {
///     ironlark::declares!();
/// }
/// ```
///
/// That mints `sound::Slam` and `archetype::Door`, reached in a real crate as
/// `protocol::sound::Slam` and `protocol::archetype::Door`. Both realms'
/// `audio::play` take the sound item directly, and
/// `ironlark::Entity::spawn` takes the archetype item directly.
///
/// Each item owns its id: the first use resolves the name once and every later
/// use reads the cell it filled, so a sound in a per-press path or an archetype
/// spawned per arrival costs one crossing into the host for the session rather
/// than one per use.
///
/// Each `[[declares.animation]]` block mints one constant of the type
/// `ironlark::protocol::Animation`. The block `id = "walking"` mints
/// `animation::Walking`, which resolves the name `walking` once, on its first
/// play. `ironlark::Entity::play_animation` takes it alone, and
/// `ironlark::Entity::play_animation_blend` takes it in a list such as
/// `[Walking, Running]`.
///
/// Each `[[declares.state-machine]]` block mints one enum, named after the
/// machine, with one variant per state in the order `states` writes them. The
/// block `id = "lid"` with `states = ["closed", "open"]` mints
/// `state_machine::Lid` with the variants `Closed` and `Open`.
/// `ironlark::Entity::enter_state` takes a variant and answers the state
/// the machine left as another, and `ironlark::Entity::current_state`
/// reads the machine as `Lid`. The enum resolves the machine and every state
/// once, on its first use, and then moves on ids alone. A state the block does
/// not write has no variant, and a verb the host answers with one refuses with
/// its number.
///
/// With no path, the manifest is `mod.toml` in the folder of the mod, one level
/// above the half. A path is resolved against the directory holding the
/// `Cargo.toml` of the crate being built. The manifest's text is included as a
/// string, so editing it rebuilds the crate.
///
/// A declared name reaches Rust with every dash-separated part capitalised, so
/// `front-door` is reached as `sound::FrontDoor`, and a name opening with a
/// digit takes the leading underscore prost's own mapping gives it, `3-way`
/// reaching `_3Way`. One rule covers a manifest name and a schema name alike,
/// and a `sound` and an `archetype` of one name are two items in two modules.
///
/// # The names no item can stand for
///
/// A name this manifest does not carry cannot be minted from it, and each kind
/// keeps its resolve for that case. Another mod's sound, and one settled at run
/// time, go through `ironlark::server::resolve::sound`, which answers an id
/// `audio::play` takes. Another mod's archetype is spelled in full,
/// `author:mod/archetype/door`, and goes through
/// `ironlark::server::resolve::archetype`, which answers an id `Entity::spawn`
/// takes. Another mod's animation is spelled in full, `author:mod/animation/walking`,
/// and goes through `ironlark::server::resolve::animation`, which answers an id
/// `Entity::play_animation` takes; it plays on a body of the rig-spec its file
/// maps onto. The playing mod need not name that mod in a `[[needs]]` block: the name
/// resolves whenever that mod is enabled in the session, and refuses with
/// `NotDeclared` when it is not. Another mod's state machine is spelled in
/// full, `author:mod/state-machine/lid`, and goes through
/// `ironlark::server::resolve::state_machine`, and each of its states through
/// `ironlark::server::resolve::state`, which answers an id `Entity::enter_state`
/// accepts. `Entity::current_state_of` reads that machine by its `id`. Each other
/// verb accepts the two forms.
///
/// # What refuses
///
/// `declares!` gives a compile error on the path in these conditions. The
/// engine does not accept the same manifest when it loads the mod.
///
/// - The manifest is missing or is not TOML.
/// - A table or record has a key that it cannot have. This includes `[mod]`.
/// - A declared `id` does not obey the name rule. The rule is `a-z` and `0-9`
///   in words, one `-` between two words, and a letter at the start.
/// - A key or table is not correct. The message gives the key or table to write.
/// - Two declared names of one type give the same Rust name. The message gives
///   the two names. Change one of them in the manifest.
/// - A declared name gives no Rust name.
/// - `declares!` has an item that is not a path, `;` or a `component` block. A
///   name with a type of data is in the schema of the mod.
/// - The manifest has `hooks = [...]` in `[declares.server]` or
///   `[declares.client]`. Remove the line. The `hooks!` line of the half names
///   its hooks.
/// - A `mod` has two `declares!` lines. The compiler tells that
///   `declares_is_written_two_times_in_this_mod` is defined multiple times.
/// - A block has no correct `id`, a type that is not one of the six, or a start
///   value of a different type.
/// - A component is in the manifest and in a block, or in two blocks.
///
/// # A component declared in code
///
/// After the path and a `;`, or with no path, `component` blocks declare components with no
/// manifest line. The block `component fall { drop_height: f32 = 1.5 }` gives
/// the same names as the manifest block with `id = "fall"` and the field
/// `drop-height`: `component::Fall`, `fall::Fields` and `fall::DropHeight`.
/// Thus each read and each write is the same for the two forms.
///
/// - The `id` of the component and of each field is its Rust name with each
///   `_` written as `-`.
/// - The type of a field is `f32`, `bool`, `String`, `Vec3`, `Quat` or `Rgba`.
/// - The start value is `1.5` or `-1.5` (a number with a point, also with the
///   `f32` suffix), `true` or `false`, a text in quotes, or a list of three or
///   four such numbers for `Vec3`, `Quat` and `Rgba`.
///
/// The host and each client know the component before the first entity
/// comes. Write the same blocks in the two halves.
///
/// One refusal is at run time instead: the compile-time check reads the
/// manifest in the source tree, and a manifest that shipped without the name it
/// saw refuses at the first use, as an unresolved name at the play or at the
/// spawn.
///
/// # The schema of the mod
///
/// `declares!` also reads the `protocol.proto` in the folder of the manifest, if
/// the mod has one: the types that travel, and the declarations that say where
/// each one goes.
///
/// A mod declares its traffic on the payload's own schema. A message carrying
/// `option (ironlark.signal)` declares a signal; an `rpc` inside
/// `service Server` declares a request. This macro compiles that file and
/// generates the Rust type for every message in it, carrying the declaration.
/// A name is written once, in the schema, and reaches every call site as a type
/// the compiler resolves.
///
/// No `protoc` is involved and nothing in the file is executed: the schema is
/// compiled in memory, so a mod's build needs no C++ toolchain.
///
/// ## The schema, and what comes out of it
///
/// A door mod announces its latch, keeps a position signal whose newer raise
/// supersedes the older, and answers one request.
///
/// ```proto
/// syntax = "proto3";
/// package mods.ironlark_door;
/// import "ironlark/options.proto";
///
/// // The `open` value changed.
/// message Latch {
///   option (ironlark.signal) = CLIENTS;
///   bool open = 1;
/// }
/// // A list of `Position` values. A newer signal replaces the signal before it.
/// message Positions {
///   option (ironlark.signal) = CLIENTS;
///   option (ironlark.transit.keep) = NEWEST;
///   repeated Position list = 1;
/// }
/// // No `option` line, thus no declaration. A different message contains it.
/// message Position { string name = 1; float x = 2; float z = 3; }
///
/// service Server { rpc Open(OpenRequest) returns (Latch); }
/// message OpenRequest { uint32 force = 1; }
/// ```
///
/// The same `declares!()` line in each half reads it. Out come the payload types — `Latch`, `Positions`, `Position`,
/// `OpenRequest` — carrying the comment above each message as their own
/// documentation, and the declaration on each type that declares. The send is
/// a method of the message, `Latch { open: true }.send()`, thus the method
/// reads the declaration from the type of the message. A message that declares two
/// times is one trait with two `impl` blocks for one type, and the compiler
/// gives the error. A message is a signal or the input of a request, not the
/// two, because each of the two gives the method `send`.
///
/// A signal's declaration carries the declared name, who hears it and how the
/// host retains it under pressure; the audience is a type, not a value, which
/// is what lets the narrowed raise take a crossing signal and refuse a bus-only
/// one before anything runs. A request's carries its name and its answer type.
///
/// Beside the types stands a module per kind, `signal` and `request`, indexing
/// what the mod declares rather than standing in for it:
/// `protocol::signal::Latch` and `protocol::Latch` are one type. A declared
/// name is the message or `rpc` name mapped to the charset a manifest and a
/// qualified id use, `PlayerPositions` reaching `player-positions`.
///
/// ## Borrowing another mod's signal
///
/// Declaring a name owns it; raising it is open to any mod in its realm. A mod
/// borrows a name by importing the owner's schema, proto's own `import`, naming
/// it by where that mod is installed:
///
/// ```proto
/// import "ironlark/buttons/protocol.proto";
/// ```
/// That mints the owner's types under the owner's own schema module and lists
/// its signals one level deeper, as `protocol::ironlark_buttons::Pressed` and
/// `protocol::signal::ironlark_buttons::Pressed`, so a borrowed and an own
/// `pressed` never rename each other.
///
/// A borrowed declaration carries the qualified name the host resolves it by,
/// `ironlark:buttons/signal/pressed`, read back from the owner's package, and
/// its audience and retention are the owner's. Its types are generated into
/// this crate rather than depended on, replacing the hand-copied struct and its
/// silent drift.
///
/// A request cannot be borrowed: that is not ruled, so an imported `service` is
/// listed nowhere and there is no name to reach one under.
///
/// An `import` inside the schema resolves against the workshop a
/// mod is installed in instead, so it names another mod's schema by that mod's
/// install path. The text is included as a string as well as compiled, so
/// editing it rebuilds the crate.
///
/// ## What the schema refuses
///
/// Every refusal is a compile error on the `declares!` line, which is the
/// one span a fault inside a `.proto` has in Rust source.
///
/// A schema that does not compile refuses with protobuf's own message, and an
/// `import` naming no installed mod's schema is one such refusal. A `package`
/// that is not `mods.<author>_<mod>` refuses, flat under the prefix because a
/// nested one shadows the platform package. A `service` named anything but
/// `Server` or `Client` refuses, its name being what says which half answers; a
/// request in `service Client` refuses too, that direction not being served.
///
/// A message or an `rpc` whose name reaches no declared name refuses, naming
/// the rule. Two declarations reaching one declared name refuse, the host
/// publishing a name once. An option value this SDK's schema does not hold
/// refuses, naming the value and its enum, which is what a mod built against a
/// newer schema gets instead of a dropped declaration.
///
/// An imported schema whose package holds more than one `_` refuses: the `-` of
/// a manifest name becomes `_` there, leaving the owner's `author:mod` id with
/// no one reading back, and a borrowed name is worthless without it.
///
/// A message carrying no option refuses nothing: it is a plain type.
#[proc_macro]
pub fn declares(input: TokenStream) -> TokenStream {
    declares::expand(input.into()).into()
}

/// The items of `ironlark::engine`: the components of the engine, made with the same code as the
/// components of `declares!`. Only the SDK uses it.
#[doc(hidden)]
#[proc_macro]
pub fn engine_components(input: TokenStream) -> TokenStream {
    declares::expand_engine(input.into()).into()
}

#[proc_macro]
pub fn server_hooks(input: TokenStream) -> TokenStream {
    hooks::expand_server(input.into()).into()
}

#[proc_macro]
pub fn client_hooks(input: TokenStream) -> TokenStream {
    hooks::expand_client(input.into()).into()
}

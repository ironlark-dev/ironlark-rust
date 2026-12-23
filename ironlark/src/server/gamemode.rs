//! The decisions of the session that only the gamemode can make.
//!
//! A session has one gamemode or none. The gamemode sets the rules for all
//! other mods, thus a decision for all the session is here. A mod that is
//! not the gamemode gets [`Refused`](crate::ErrorKind::Refused). Each
//! mod gets it when the session has no gamemode.
//!
//! # The automatic spawn of new players
//!
//! The host puts each new player into a body. A gamemode can do this work. It
//! starts [`disable_auto_spawn`] one time, and then it puts each new
//! player into a body. The host puts no player into a body before each server
//! half completes its [`init`](crate::server::hooks). Thus a change in
//! `init` applies before the first body.
//!
//! ```
//! // This line imports `Context`, `Player` and `gamemode`.
//! use ironlark::server::prelude::*;
//!
//! ironlark::server::hooks!(init);
//!
//! async fn init() {
//!     // After this line, this mod must give a body to each new player.
//!     if let Err(e) = gamemode::disable_auto_spawn().await {
//!         log::error!("arena is not the gamemode: {e}");
//!     }
//! }
//! ```

use crate::error::Result;

/// Stops the automatic spawn of the host for new players.
///
/// After this function, the host does not put a new player into a body. The
/// gamemode must do this work. [`Entity::spawn`](crate::Entity::spawn) makes a
/// body for each new player, and [`Spawn::id`](crate::server::Spawn::id) gives the
/// body an `id`. [`Player::control`](crate::server::Player::control) then gives
/// the body to the player.
///
/// This function is in [`server::gamemode`](crate::server::gamemode), and
/// `server::prelude` contains it. A mod can be the gamemode when its manifest
/// has `roles = ["gamemode"]`. The session selects one of these mods.
///
/// # Example
///
/// The [`hooks!`](crate::server::hooks) line names the hook functions of the
/// server half of the mod.
///
/// ```
/// // This line imports `Context`, `Player` and `gamemode`.
/// use ironlark::server::prelude::*;
///
/// // A mod can be the `gamemode` because its `mod.toml` contains:
/// //
/// // `[mod]`
/// // `version = "0.1.0"`
/// // `roles = ["gamemode"]`
/// //
/// // The session then finds the mod in the server configuration, in
/// // `[session] gamemode`. If that is empty, it uses the only installed mod with `roles = ["gamemode"]`.
/// ironlark::server::hooks!(init, on_join);
///
/// // The host starts `init` one time when this half loads, before all other hooks.
/// // Thus the change applies before the session puts a player in the world.
/// async fn init() {
///     if let Err(e) = gamemode::disable_auto_spawn().await {
///         log::error!("arena is not the gamemode: {e}");
///     }
/// }
///
/// async fn on_join(_ctx: Context, _player: Player) {
///     // This mod must give a body to each new player.
/// }
/// ```
///
/// # Errors
///
/// Only the gamemode of the session can use this function. A different mod
/// gets [`Refused`](crate::ErrorKind::Refused), and the message gives the name
/// of the gamemode, or tells that the session has no gamemode.
///
/// # When the change applies
///
/// The host puts no player into a body before the load of each server mod of
/// the session is complete or stops with an error. Thus a change in `init`
/// applies before the first player gets a body. A mod that does not load does
/// not start `init`, and the host does not wait for it. A change after `init`
/// applies to the subsequent new players. It does not move a player that is in
/// the session.
///
/// The host stops the session when it does not make bodies and the gamemode
/// is not in the session. Then no mod can give a body to a player.
///
/// When the mod operates out of the engine, there is no session. The SDK keeps
/// a record of each command, and a test reads the records with
/// [`take_spawn_commands`](crate::testing::take_spawn_commands).
pub async fn disable_auto_spawn() -> Result<()> {
    crate::host::gamemode::disable_auto_spawn().await
}

/// Starts the automatic spawn of the host for new players again.
///
/// The automatic spawn is on at the start of a session. Thus a gamemode uses
/// this function only after [`disable_auto_spawn`]. A player that came
/// into the session while the automatic spawn was off stays with no body.
///
/// The rules of [`disable_auto_spawn`] apply: only the gamemode of the
/// session can use this function.
///
/// ```
/// // This line imports `Context` and `gamemode`.
/// use ironlark::server::prelude::*;
///
/// ironlark::server::hooks!(on_tick);
///
/// async fn on_tick(_ctx: Context, _dt: f32) {
///     // The game is at its end. The host gives a body to each new player again.
///     if let Err(e) = gamemode::enable_auto_spawn().await {
///         log::error!("arena is not the gamemode: {e}");
///     }
/// }
/// ```
pub async fn enable_auto_spawn() -> Result<()> {
    crate::host::gamemode::enable_auto_spawn().await
}

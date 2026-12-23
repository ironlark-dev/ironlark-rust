//! Reading the map the session is running.
//!
//! A map is data rather than a mod. It carries geometry, an environment,
//! and the points it suggests bodies appear at. [`spawn_points`] answers
//! with those points, and a gamemode decides what to do with them. Handing
//! them out in turn across joins spreads players out, taking one as an
//! anchor measures from a fixed place, and ignoring them and computing a
//! placement of its own is equally allowed.
//!
//! The answer is never empty. A map that suggests no point of its own is
//! answered with the engine's single fallback point instead, so a gamemode
//! dividing the list across arrivals never divides by nothing.
//!
//! Read-only, because the map belongs to the session rather than to any mod.
//! Nothing here changes what is loaded, and nothing here refuses.
//!
//! ```
//! // This line imports `Context`, `Player`, `Entity` and `map`.
//! use ironlark::server::prelude::*;
//! # mod protocol { ironlark::declares!("doctest/mod.toml"); }
//!
//! // The point for the next new player. Thus the players do not all start at one point.
//! ironlark::state! {
//!     static NEXT: usize = 0;
//! }
//!
//! ironlark::server::hooks!(on_join);
//!
//! async fn on_join(_ctx: Context, player: Player) {
//!     let points = map::spawn_points().await;
//!     // An empty list shows that the host did not give the points. Thus the mod
//!     // examines the length before it uses an index.
//!     if points.is_empty() {
//!         log::error!("the map answered no points");
//!         return;
//!     }
//!     let index = NEXT.get();
//!     NEXT.update(|n| n + 1);
//!     let at = points[index % points.len()];
//!     // `declares!` makes `protocol::archetype::Mannequin` from the
//!     // `[[declares.archetype]] id = "mannequin"` block of this mod. It is a model with
//!     // a capsule shape that it moves with.
//!     match Entity::spawn(protocol::archetype::Mannequin, at).await {
//!         Ok(body) => {
//!             if let Err(e) = player.control(body).await {
//!                 log::error!("the body is nobody's: {e}");
//!             }
//!         }
//!         Err(e) => log::error!("no body for the arrival: {e}"),
//!     }
//! }
//! ```

use crate::server::entity::SpawnPoint;

/// Answers the spawn points the loaded map declares, in the order it declares
/// them.
///
/// Each entry is a [`SpawnPoint`], a position and a
/// yaw in radians, which is what
/// [`Entity::spawn`](crate::Entity::spawn) takes. The map stores its
/// yaw in degrees and the host converts.
///
/// The list binds nobody. Two callers read it: the host, which picks one at
/// random per arrival for as long as it is placing arrivals, and a gamemode,
/// which reads it to place arrivals itself. A gamemode may hand the points out
/// in turn, take one as a fixed anchor, or ignore them for a placement it
/// computes. Where a participant stands is whichever of those two acted.
///
/// A gamemode that places arrivals itself stops the host first through
/// [`gamemode::disable_auto_spawn`](crate::server::gamemode::disable_auto_spawn), or both act on one
/// arrival. With the host stopped, nobody is placed until this mod spawns them.
///
/// The answer describes the map loaded now, and a session that changes map
/// answers differently after it.
///
/// It reaches this crate through [`server::map`](crate::server::map), which
/// the server prelude carries. Server realm, because the entity verbs it feeds
/// are. The map belongs to the session, so nothing on this surface changes what
/// is loaded or adds a point to it.
///
/// ```
/// // This line imports `Context`, `Player`, `Entity` and `map`.
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
///
/// // The point for the next new player. Thus the players do not all start at one point.
/// ironlark::state! {
///     static NEXT: usize = 0;
/// }
///
/// ironlark::server::hooks!(on_join);
///
/// async fn on_join(_ctx: Context, player: Player) {
///     let points = map::spawn_points().await;
///     // The mod examines the length before it uses an index. An empty list shows that
///     // the host did not give the points. An index into it stops this mod.
///     if points.is_empty() {
///         log::error!("the map answered no points");
///         return;
///     }
///     let index = NEXT.get();
///     NEXT.update(|n| n + 1);
///     let at = points[index % points.len()];
///     // `declares!` makes `protocol::archetype::Mannequin` from the
///     // `[[declares.archetype]] id = "mannequin"` block of this mod. It is a model with
///     // a capsule shape that it moves with.
///     match Entity::spawn(protocol::archetype::Mannequin, at).await {
///         Ok(body) => {
///             if let Err(e) = player.control(body).await {
///                 log::error!("the body is nobody's: {e}");
///             }
///         }
///         Err(e) => log::error!("no body for the arrival: {e}"),
///     }
/// }
/// ```
///
/// # Nothing refuses, and what an empty answer means
///
/// There is no [`Result`](crate::Result) here. A map that declares no point of
/// its own yields the engine's own fallback point instead of nothing, so in a
/// running session the answer holds at least one entry.
///
/// An empty answer is therefore not "this map declares none". It is the host
/// failing to answer at all, which it does by handing back an empty list and
/// writing its own log line. A caller that indexes straight into the result
/// panics on exactly that case, and a panicking guest costs the mod its whole
/// instance. Take the length into account before indexing, and return when the
/// lookup finds nothing.
///
/// # On the build machine
///
/// Off the session target this answers one point at the origin. A gamemode
/// test written against it has exactly one spawn to hand out, so logic that
/// rotates through several never advances and passes for a reason that has
/// nothing to do with what it is proving. Give placement logic its own list to
/// work from when the test is about the distribution rather than about the
/// call.
pub async fn spawn_points() -> Vec<SpawnPoint> {
    crate::host::map::spawn_points().await
}

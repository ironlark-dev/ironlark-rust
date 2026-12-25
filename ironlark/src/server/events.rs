//! The types that the host gives to the server hooks with a player or an
//! entity.

use super::entity::Entity;

/// An item that a touch or a `raycast` finds: the body of a player, a
/// different entity, or the map.
///
/// The hook [`on_contact`](crate::server::hooks) gets one with each edge. A [`RayHit`](crate::server::spatial::RayHit) contains one, and
/// [`intersections`](crate::server::spatial::intersections) gives a list.
///
/// The value also sets the cause of the touch. The cause is
/// [`Cause::Player`](crate::Cause::Player) for a body, and
/// [`Cause::Engine`](crate::Cause::Engine) for each other value.
///
/// `ironlark` and `server::prelude` contain it, because a client half can also
/// keep one. The type is `#[non_exhaustive]`, thus a `match` on it must have
/// the arm `_`. That arm gets no value.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `Context`, `PhysicsObject`, `ContactEdge`, `Entity` and `Vec3` come
/// // from the `prelude` import above. This mod gets the touch only because its
/// // `mod.toml` declares an archetype with `contact = true` in `[[declares.archetype]]`.
/// ironlark::server::hooks!(on_contact);
///
/// async fn on_contact(
///     _ctx: Context,
///     _entity: Entity,
///     other: PhysicsObject,
///     _point: Vec3,
///     _edge: ContactEdge,
/// ) {
///     match other {
///         PhysicsObject::Player { player, .. } => log::info!("{player} is in the area"),
///         PhysicsObject::Entity(thing) => log::info!("{thing} stopped in the area"),
///         _ => {}
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PhysicsObject {
    /// A body that a player controls.
    Player {
        /// The player, as its [`SessionId`](crate::SessionId).
        player: crate::ids::SessionId,
        /// The body that the player controls. The functions of [`Entity`]
        /// operate on it.
        body: Entity,
    },
    /// A different entity: an entity of an archetype, or a body that no player
    /// controls. [`Entity::id`] gives the `id` that its owner gave it.
    Entity(Entity),
    /// The map, not an entity.
    MapGeometry,
}

/// The start or the stop of a touch.
///
/// Only these two edges go to a mod. The data of each frame does not go to a
/// mod. To know if an item is on its entity, a mod counts the edges.
///
/// For example, a light is on while a player is in an area.
/// [`Started`](ContactEdge::Started) adds one to a count,
/// [`Ended`](ContactEdge::Ended) removes one, and the light changes only
/// when the count goes to zero or from zero. When a second player goes into
/// the area, the light does not change. The light goes off when the last player
/// goes out.
///
/// Only an archetype that the mod declares with `contact = true` in its
/// manifest gives these edges.
///
/// The server half gets this type from a hook, thus no error is possible.
///
/// # The pairs of edges
///
/// A count of the edges is correct, because the host keeps the pairs.
///
/// - The host gives one pair for each entity and each item that touches it.
///   Only the first [`Started`](ContactEdge::Started) and the last
///   [`Ended`](ContactEdge::Ended) of one pair go to the mod. Thus an
///   entity with many colliders that touch the same body gives one pair.
/// - When an entity touches one of its colliders, the host gives no edge.
/// - When the queue is full, the host removes a full pair, not one half of it.
///   A mod can get no edge for a touch, but its count stays correct.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `ironlark::state!` declares the values that this mod keeps from one hook to
/// // the next. `ContactEdge`, `PhysicsObject`, `Entity`, `Vec3` and `Context`
/// // come from the `prelude` import above.
/// ironlark::state! {
///     static IN_THE_AREA: u32 = 0;
/// }
///
/// ironlark::server::hooks!(on_contact);
///
/// async fn on_contact(
///     _ctx: Context,
///     _entity: Entity,
///     _other: PhysicsObject,
///     _point: Vec3,
///     edge: ContactEdge,
/// ) {
///     IN_THE_AREA.update(|count| match edge {
///         ContactEdge::Started => count + 1,
///         ContactEdge::Ended => count.saturating_sub(1),
///     });
///     log::info!("{} in the area", IN_THE_AREA.get());
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactEdge {
    /// The touch started.
    Started,
    /// The touch stopped.
    Ended,
}

/// The cause that a player went out of the session.
///
/// [`on_leave`](crate::server::hooks) gets it with the player. The host gives [`Quit`](LeaveReason::Quit) for each player, because
/// the host sees only that the connection stopped.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `Context`, `Player` and `LeaveReason` come from the `prelude`.
/// ironlark::server::hooks!(on_leave);
///
/// async fn on_leave(_ctx: Context, player: Player, reason: LeaveReason) {
///     match reason {
///         LeaveReason::Quit => log::info!("{player} stopped the session"),
///         LeaveReason::Kicked => log::info!("a gamemode removed {player}"),
///         LeaveReason::Timeout => log::info!("the connection of {player} stopped"),
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaveReason {
    /// The player stopped the session.
    Quit,
    /// A gamemode removed the player.
    Kicked,
    /// The connection of the player stopped.
    Timeout,
}

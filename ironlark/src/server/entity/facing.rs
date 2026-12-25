//! The item that a body turns with: the view of its player, or its travel.

use super::Entity;
use crate::error::Result;

/// The item that a body turns with while it moves: the view of its player, or
/// the direction of its travel.
///
/// A body that a player controls starts with [`View`](Facing::View). It
/// turns when the view of the player turns. Each other body starts with
/// [`Travel`](Facing::Travel). A gamemode can set
/// [`Travel`](Facing::Travel) on the body of the player one time with
/// [`Entity::set_facing`]. Then the view turns freely, and the body turns
/// to the direction of its travel.
///
/// The move keys operate the same with the two values: forward is the
/// direction of the view.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `Facing` and `Entity` come from the `prelude`.
/// async fn facing_travel_always(body: Entity) -> Result<()> {
///     body.set_facing(Facing::Travel).await
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facing {
    /// The body turns with the view of its player, at each tick. When the
    /// view turns, the body turns. Only a body that a player controls has a
    /// view.
    View,
    /// The body turns to the direction of its travel, at the
    /// `ground.turn-speed` of its archetype. When it does not move, it keeps
    /// its direction. The view turns independently.
    Travel,
}

impl Entity {
    /// Sets the item that this body turns with.
    ///
    /// [`Facing::View`] turns the body with the view of its player at each
    /// tick. With [`Facing::Travel`], the view turns independently, and the
    /// body turns to the direction of its travel at the `ground.turn-speed` of
    /// its archetype. With the two values, the move keys move the body to the
    /// direction of the view.
    ///
    /// The value stays on the body when its player releases it, and when a
    /// different player gets the control of it. When no mod set the value, the
    /// body turns with the view while a player controls it, and with its travel
    /// at other times.
    ///
    /// The example changes the value on the body of a player, for example when
    /// the player pushes a key.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // `Facing`, `Player` and `Entity` come from the `prelude`.
    /// async fn facing_travel(player: Player) -> Result<()> {
    ///     match player.body().await? {
    ///         Some(body) => body.set_facing(Facing::Travel).await,
    ///         // The player has no body at this time.
    ///         None => Ok(()),
    ///     }
    /// }
    ///
    /// async fn facing_view(player: Player) -> Result<()> {
    ///     match player.body().await? {
    ///         Some(body) => body.set_facing(Facing::View).await,
    ///         None => Ok(()),
    ///     }
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Facing::View`] on a body that no player controls gets
    /// [`Other`](crate::ErrorKind::Other) with the body in the message, because
    /// the body has no view. An entity that a player cannot control gets the
    /// same error. The rules of [`set_component`](Entity::set_component) apply
    /// to the entity, and a mod that cannot change it gets
    /// [`Refused`](crate::ErrorKind::Refused). An entity that is not in the
    /// world gets [`Gone`](crate::ErrorKind::Gone).
    pub async fn set_facing(self, facing: Facing) -> Result<()> {
        crate::host::entity::set_facing(self, facing).await
    }
}

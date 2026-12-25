//! One play of animations that one mod started on one body.

use super::Entity;
use crate::error::Result;
use crate::ids::{AnimationId, SourceId, Tick};

/// One play of animations that one mod started on one body.
///
/// [`Entity::play_animation`] and [`Entity::play_animation_blend`] give the
/// play that they started, and [`Entity::animations`] lists the plays of all
/// mods on a body. A body keeps one play for each mod. A new play of a mod
/// replaces its previous play. The body and the mod in
/// [`played_by`](PlayedAnimation::played_by) and the
/// [`start_tick`](PlayedAnimation::start_tick) identify one play.
///
/// Each mod can read the plays of all mods. Only the mod in `played_by` can
/// stop a play, with [`stop`](PlayedAnimation::stop).
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `declares!` makes `protocol::animation::Lift` from the animation block
/// // `id = "lift"` of the manifest. The real crate writes `mod protocol { ironlark::declares!(); }`.
/// // `Entity`, `AtEnd`, `PlayedAnimation` and `Result` come from the `prelude`.
/// async fn start_lift(crane: Entity) -> Result<PlayedAnimation> {
///     crane.play_animation(protocol::animation::Lift, AtEnd::Loop).await
/// }
///
/// // The mod keeps the play, and stops it when the load is at the top.
/// async fn stop_lift(lift: &PlayedAnimation) -> Result<()> {
///     lift.stop().await
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayedAnimation {
    /// The body that plays the animations.
    pub body: Entity,
    /// The animations of the play. A play of many animations mixes them by the
    /// speed of the body.
    pub animations: Vec<AnimationId>,
    /// The mod that started the play.
    pub played_by: SourceId,
    /// The tick that the play started on.
    pub start_tick: Tick,
}

impl PlayedAnimation {
    /// Stops this play on its body, for all players. The play becomes
    /// transparent during a short time, and the animation below it shows
    /// again.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // `declares!` makes `protocol::animation::Lift` from the animation block
    /// // `id = "lift"` of the manifest. The real crate writes `mod protocol { ironlark::declares!(); }`.
    ///
    /// // The `crane` lifts, and then the mod stops the lift.
    /// async fn lift_then_stop(crane: Entity) {
    ///     let lift = match crane.play_animation(protocol::animation::Lift, AtEnd::Loop).await {
    ///         Ok(lift) => lift,
    ///         Err(e) => {
    ///             log::warn!("the crane did not lift: {e}");
    ///             return;
    ///         }
    ///     };
    ///     if let Err(e) = lift.stop().await {
    ///         log::warn!("the crane did not stop the lift: {e}");
    ///     }
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Refused`](crate::ErrorKind::Refused) when `played_by` is not this mod.
    /// The play continues.
    ///
    /// [`Gone`](crate::ErrorKind::Gone) when the play is not on the body. Thus
    /// it is complete, it stopped, or a newer play of this mod replaced it.
    /// The newer play continues. [`Gone`](crate::ErrorKind::Gone) also for a
    /// body that is not in the world.
    ///
    /// # Speed
    ///
    /// One operation in the host. It waits for one frame of the world.
    pub async fn stop(&self) -> Result<()> {
        crate::host::entity::stop_animation(self.body, self.played_by, self.start_tick).await
    }
}

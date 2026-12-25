//! The animations of a body: play one animation or a mix of many on it, and
//! read the plays on it.

use super::animation_play::{AnimationPlayInput, MOST_BLENDED};
use super::capped::Capped;
use super::{AnimationPlay, AtEnd, Entity, PlayedAnimation};
use crate::HostOperation;
use crate::error::Result;
use crate::protocol::Animation;

impl Entity {
    /// Plays one animation on this body for all players. The play replaces the
    /// play of this mod on the body.
    ///
    /// It gives an [`AnimationPlay`]. The `.await` starts the play and gives
    /// the [`PlayedAnimation`], and [`PlayedAnimation::stop`] stops it.
    /// [`until`](AnimationPlay::until) gives the states that stop the play.
    /// `Ok` tells that the host started the play. It does not tell that a
    /// player saw it.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // `declares!` makes `protocol::animation::Lift` from the animation block
    /// // `id = "lift"` of the manifest. The real crate writes `mod protocol { ironlark::declares!(); }`.
    /// // `Entity`, `AtEnd`, `PlayedAnimation` and `Result` come from the `prelude`.
    /// async fn lift_load(crane: Entity) -> Result<PlayedAnimation> {
    ///     crane.play_animation(protocol::animation::Lift, AtEnd::Finish).await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) for a name that no block
    /// declares, or a number that this session did not give. Also for an
    /// animation when its file did not load in this session.
    ///
    /// [`Refused`](crate::ErrorKind::Refused) for these conditions:
    ///
    /// - The file of the animation maps onto a different `rig-spec` than the
    ///   body.
    /// - The body shows no model with a `skeleton`.
    /// - The file of the animation did not load when this mod started a newer
    ///   play on the same body. The first play does not start.
    /// - This mod cannot write on the body. [`set_component`](Entity::set_component)
    ///   gives that rule.
    ///
    /// [`Gone`](crate::ErrorKind::Gone) for a body that is not in the world.
    ///
    /// [`Other`](crate::ErrorKind::Other) with the text of the host when the
    /// session did not start its count of ticks.
    ///
    /// The states of [`until`](AnimationPlay::until) add their errors.
    ///
    /// # Speed
    ///
    /// One operation in the host. It waits for one frame of the world, or for
    /// the file of the animation.
    pub fn play_animation(
        self,
        animation: impl Into<Animation>,
        at_end: AtEnd,
    ) -> AnimationPlay<
        impl HostOperation<AnimationPlayInput, Output = Result<PlayedAnimation>> + Copy,
    > {
        let mut animations = Capped::new();
        animations.push(animation.into());
        AnimationPlay::new(self, animations, at_end)
    }

    /// Plays many animations on this body for all players as one play. The
    /// play mixes them by the forward speed of the body, and starts again at
    /// the last frame. The play replaces the play of this mod on the body.
    ///
    /// Each animation has the forward speed that its `[[declares.animation]]`
    /// block gives in `velocity-forward`. With no `velocity-forward`, the
    /// speed is the distance that its file moves the body in one second. One
    /// animation can have no speed, for example a stop position. It shows
    /// while the body does not move. The speed of the body selects the two
    /// animations nearest to it, and mixes them. All animations of the play
    /// use one `phase`, thus their steps agree.
    ///
    /// The list can be an `array`, a `slice` or a `Vec`. It can have animations
    /// of this mod, numbers of animations, or the two. It gives an
    /// [`AnimationPlay`], as [`play_animation`](Entity::play_animation) does.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // `declares!` makes the three items from the `[[declares.animation]]` blocks
    /// // `idle`, `walking` and `running` of the manifest. The last two give
    /// // `velocity-forward`. The real crate writes `mod protocol { ironlark::declares!(); }`.
    /// use protocol::animation::{Idle, Running, Walking};
    ///
    /// async fn move_freely(body: Entity) -> Result<PlayedAnimation> {
    ///     body.play_animation_blend([Idle, Walking, Running]).await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`TooLarge`](crate::ErrorKind::TooLarge) for a list of more than eight,
    /// before the SDK finds a name of the list.
    ///
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) for a name that no block
    /// declares, or a number that this session did not give. Also for an
    /// animation when its file did not load in this session. The text of the
    /// host gives its position in the list.
    ///
    /// [`Refused`](crate::ErrorKind::Refused) for these conditions. The text
    /// of the host gives the animation and the change to make.
    ///
    /// - The list is empty.
    /// - Two animations have the same forward speed.
    /// - An animation has no `velocity-forward`, and the feet of the body and
    ///   its travel do not measure one.
    /// - The file of an animation maps onto a different `rig-spec` than the
    ///   body.
    /// - The body shows no model with a `skeleton`.
    /// - A file did not load when this mod started a newer play on the same
    ///   body. The first play does not start.
    /// - This mod cannot write on the body.
    ///
    /// [`Gone`](crate::ErrorKind::Gone) for a body that is not in the world.
    ///
    /// [`Other`](crate::ErrorKind::Other) with the text of the host when the
    /// session did not start its count of ticks.
    ///
    /// # Speed
    ///
    /// One operation in the host. It waits for one frame of the world, or for
    /// the files of the animations.
    pub fn play_animation_blend<A: Into<Animation>>(
        self,
        animations: impl IntoIterator<Item = A>,
    ) -> AnimationPlay<
        impl HostOperation<AnimationPlayInput, Output = Result<PlayedAnimation>> + Copy,
    > {
        let mut listed = Capped::<Animation, MOST_BLENDED>::new();
        for animation in animations {
            listed.push(animation.into());
        }
        AnimationPlay::new(self, listed, AtEnd::Loop)
    }

    /// Each play on this body, newest first: one [`PlayedAnimation`] for each
    /// mod that plays animations on the body. A play that is complete or that
    /// stopped is not in the list. Each mod can read each body.
    ///
    /// A mod finds its play when it compares
    /// [`played_by`](PlayedAnimation::played_by) with
    /// [`SourceId`](crate::SourceId)`::own`, and stops it with
    /// [`PlayedAnimation::stop`].
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // `Entity`, `SourceId`, `PlayedAnimation` and `Result` come from the `prelude`.
    /// // The play of this mod on the `crane`, if there is one.
    /// async fn play_of_this_mod(crane: Entity) -> Result<Option<PlayedAnimation>> {
    ///     let this_mod = SourceId::own()?;
    ///     let plays = crane.animations().await?;
    ///     Ok(plays.into_iter().find(|play| play.played_by == this_mod))
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`Gone`](crate::ErrorKind::Gone) for a body that is not in the world.
    ///
    /// [`Other`](crate::ErrorKind::Other) with the text of the host when the
    /// session did not start its count of ticks.
    ///
    /// # Speed
    ///
    /// One operation in the host. It waits for one frame of the world. The
    /// list has one entry for each mod that plays animations on the body.
    pub async fn animations(self) -> Result<Vec<PlayedAnimation>> {
        crate::host::entity::animations(self).await
    }
}

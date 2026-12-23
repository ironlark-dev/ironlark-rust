//! A play of animations that the mod prepared and did not start.

use core::future::IntoFuture;

use super::capped::Capped;
use super::{AtEnd, Entity, PlayedAnimation};
use crate::HostOperation;
use crate::error::Result;
use crate::ids::{AnimationId, SourceId, StateId};
use crate::protocol::{Animation, MachineState, StateSource};

/// The most animations in one play. The host gives an error for more.
pub(super) const MOST_BLENDED: usize = 8;

/// The most states that stop one play. The host gives an error for more.
const MOST_ENDING_STATES: usize = 8;

/// A play of animations on a body that the mod prepared and did not start.
///
/// [`play_animation`](Entity::play_animation) and
/// [`play_animation_blend`](Entity::play_animation_blend) give it, and the
/// `.await` starts the play and gives the [`PlayedAnimation`]. The SDK sends
/// no data to the host before the `.await`. Thus a play with no `.await` does
/// not start, and the `must_use` message shows that error. The methods that
/// change the play come before the `.await`.
///
/// [`until`](AnimationPlay::until) gives the states that stop the play. In
/// this example, the body plays the animation until it moves or goes off the
/// ground. These are states of the movement machine of its archetype.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol {
/// #     ironlark::declares!("doctest/mod.toml");
/// #     pub mod state_machine {
/// #         ironlark::__declared_state_machine!(
/// #             Movement,
/// #             "movement",
/// #             [Still = "still", Moving = "moving", Airborne = "airborne"]
/// #         );
/// #     }
/// # }
/// // `protocol` is `ironlark::declares!("../mod.toml")` for a manifest that
/// // declares the animation `idle` and the machine `movement` with the states
/// // `still`, `moving` and `airborne`. The real crate writes `mod protocol { ironlark::declares!(); }`.
/// use protocol::state_machine::Movement;
///
/// async fn dance(body: Entity) -> Result<PlayedAnimation> {
///     body.play_animation(protocol::animation::Idle, AtEnd::Loop)
///         .until([Movement::Moving, Movement::Airborne])
///         .await
/// }
/// ```
///
/// It is `Copy`. Thus a mod can keep a prepared play, and start it
/// subsequently. `futures::join!` gets a `future`. Give it
/// `play.into_future()`.
///
/// # Errors
///
/// The `.await` gives the errors of the function that made the play, and the
/// errors of [`until`](AnimationPlay::until). A play that the mod prepares
/// gives no error before the `.await`.
#[must_use = "an animation plays when awaited"]
#[derive(Clone, Copy)]
pub struct AnimationPlay<Op> {
    input: AnimationPlayInput,
    operation: Op,
}

#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct AnimationPlayInput {
    body: Entity,
    animations: Capped<Animation, MOST_BLENDED>,
    at_end: AtEnd,
    until: Capped<StateSource, MOST_ENDING_STATES>,
}

impl AnimationPlay<()> {
    pub(super) fn new(
        body: Entity,
        animations: Capped<Animation, MOST_BLENDED>,
        at_end: AtEnd,
    ) -> AnimationPlay<
        impl HostOperation<AnimationPlayInput, Output = Result<PlayedAnimation>> + Copy,
    > {
        AnimationPlay {
            input: AnimationPlayInput {
                body,
                animations,
                at_end,
                until: Capped::new(),
            },
            operation: play_animation,
        }
    }
}

impl<Op> AnimationPlay<Op> {
    /// The states that stop the play. The play continues only while the body
    /// is in none of them.
    ///
    /// The play does not start while the body is in one of them. Then the
    /// `.await` gives [`AlreadyInState`](crate::ErrorKind::AlreadyInState),
    /// and [`Error::state`](crate::Error::state) gives the state. Thus the mod
    /// can tell "stand still" from "land first". This is also correct for a
    /// play that waited for its file.
    ///
    /// After the start, the host stops the play in the tick that the body goes
    /// into one of the states, as [`PlayedAnimation::stop`] does. No mod code
    /// operates for it. A state that the body goes into and out of in one tick
    /// of the host does not stop the play.
    ///
    /// The states are of one machine, in the form that
    /// [`enter_state`](Entity::enter_state) gets. For a machine of this mod,
    /// use the values of the `enum` that `declares!` makes. For the machine of
    /// a different mod, use the [`StateId`] values that
    /// [`resolve::state`](crate::server::resolve::state) gives. For the states
    /// of a second machine, use `until` again. The maximum is eight states.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // `declares!` makes `protocol::animation::Idle` from the animation block
    /// // `id = "idle"` of the manifest. The real crate writes `mod protocol { ironlark::declares!(); }`.
    ///
    /// // The movement machine of a different mod, and two of its states by name.
    /// async fn wave(body: Entity) -> Result<PlayedAnimation> {
    ///     let movement = resolve::state_machine("author:mod/state-machine/movement")?;
    ///     let moving = resolve::state(movement, "moving")?;
    ///     let airborne = resolve::state(movement, "airborne")?;
    ///     body.play_animation(protocol::animation::Idle, AtEnd::Finish)
    ///         .until([moving, airborne])
    ///         .await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`TooLarge`](crate::ErrorKind::TooLarge) for more than eight states,
    /// before the SDK finds a name.
    ///
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) for a machine or a state
    /// that no mod declares.
    ///
    /// [`NotCarried`](crate::ErrorKind::NotCarried) for a state of a
    /// machine that the archetype of the body does not have. Thus an animation
    /// with this stop plays only on bodies that have that machine.
    ///
    /// [`AlreadyInState`](crate::ErrorKind::AlreadyInState) for a body in one
    /// of the states.
    pub fn until<S: MachineState>(mut self, states: impl IntoIterator<Item = S>) -> Self {
        for state in states {
            self.input.until.push(state.source());
        }
        self
    }
}

impl<Op: HostOperation<AnimationPlayInput>> IntoFuture for AnimationPlay<Op> {
    type Output = Op::Output;
    type IntoFuture = Op::Future;

    fn into_future(self) -> Op::Future {
        self.operation.start(self.input)
    }
}

async fn play_animation(input: AnimationPlayInput) -> Result<PlayedAnimation> {
    input.animations.within_the_cap("animations")?;
    input.until.within_the_cap("states")?;
    let animations = input
        .animations
        .iter()
        .map(|animation| animation.id())
        .collect::<Result<Vec<AnimationId>>>()?;
    let until = input
        .until
        .iter()
        .map(|state| state.id())
        .collect::<Result<Vec<StateId>>>()?;
    let played_by = SourceId::own()?;
    let start_tick =
        crate::host::entity::play_animation(input.body, &animations, input.at_end, until).await?;
    Ok(PlayedAnimation {
        body: input.body,
        animations,
        played_by,
        start_tick,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEVER_RESOLVED: Animation =
        Animation::declared("never", || panic!("no name resolves before the cap"));

    #[test]
    fn states_named_over_several_calls_count_toward_one_cap() {
        let play = Entity::new(1)
            .play_animation(NEVER_RESOLVED, AtEnd::Loop)
            .until([StateId(1), StateId(2), StateId(3), StateId(4), StateId(5)])
            .until([StateId(6), StateId(7), StateId(8), StateId(9)]);
        let Err(refusal) = play.input.until.within_the_cap("states") else {
            panic!("nine states are past the cap");
        };
        assert_eq!(
            refusal.message(),
            "a list of 9 states exceeds the cap of 8 states"
        );
    }
}

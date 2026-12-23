//! What a play takes: an animation, by the name a block declares or by its id.

use std::fmt;

use crate::error::Result;
use crate::ids::AnimationId;

/// One animation, as
/// [`Entity::play_animation`](crate::Entity::play_animation) and
/// [`Entity::play_animation_blend`](crate::Entity::play_animation_blend)
/// take it. It holds either the name of a `[[declares.animation]]` block of
/// this mod, which resolves once on its first play, or an [`AnimationId`] that
/// [`resolve::animation`](crate::server::resolve::animation) answers for any
/// enabled mod's animation.
///
/// `declares!` mints one constant of this type per animation block, so the
/// block `id = "walking"` is `protocol::animation::Walking`. An id converts
/// with `From`, so one list holds this mod's animations and another mod's.
///
/// An `Animation` prints with `{:?}` but does not compare. A name and an id
/// can be one animation, and only the host can tell, so two values that
/// compare are the [`AnimationId`]s the host answers.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `protocol` is `ironlark::declares!("../mod.toml")` for a manifest with the
/// // block `[[declares.animation]] id = "walking"`. `their_run` is an animation of
/// // a different mod, and `resolve::animation` found it. `Entity`, `AnimationId`,
/// // `PlayedAnimation` and `Result` come from the `prelude`.
/// async fn walk_into_their_run(body: &Entity, their_run: AnimationId) -> Result<PlayedAnimation> {
///     body.play_animation_blend([protocol::animation::Walking, their_run.into()])
///         .await
/// }
/// ```
#[derive(Clone, Copy)]
pub struct Animation {
    source: Source,
}

#[derive(Clone, Copy)]
enum Source {
    Declared {
        name: &'static str,
        resolve: fn() -> Result<AnimationId>,
    },
    Id(AnimationId),
}

impl Animation {
    /// The animation the block `name` declares, which `resolve` turns into its id. Generated,
    /// not written by hand.
    #[doc(hidden)]
    pub const fn declared(name: &'static str, resolve: fn() -> Result<AnimationId>) -> Self {
        Self {
            source: Source::Declared { name, resolve },
        }
    }

    /// The id, resolving the name now if it has not been yet.
    pub(crate) fn id(self) -> Result<AnimationId> {
        match self.source {
            Source::Declared { resolve, .. } => resolve(),
            Source::Id(id) => Ok(id),
        }
    }
}

impl From<AnimationId> for Animation {
    fn from(id: AnimationId) -> Self {
        Self {
            source: Source::Id(id),
        }
    }
}

impl From<&AnimationId> for Animation {
    fn from(id: &AnimationId) -> Self {
        Self::from(*id)
    }
}

impl From<&Animation> for Animation {
    fn from(animation: &Animation) -> Self {
        *animation
    }
}

impl fmt::Debug for Animation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.source {
            Source::Declared { name, .. } => f.debug_tuple("Animation").field(&name).finish(),
            Source::Id(id) => f.debug_tuple("Animation").field(&id).finish(),
        }
    }
}

#[doc(hidden)]
pub fn resolve_animation_once(
    cell: &crate::State<Option<AnimationId>>,
    name: &'static str,
) -> Result<AnimationId> {
    crate::protocol::resolved::resolve_once(cell, || crate::shared::resolve::animation(name))
}

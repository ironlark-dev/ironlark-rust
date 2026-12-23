//! The step that an animation does at its last frame.

/// The step that an animation does when it gets to its last frame.
///
/// A play of many animations from
/// [`play_animation_blend`](crate::Entity::play_animation_blend) always uses
/// `Loop`.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `declares!` makes `protocol::animation::Lift` from the animation block
/// // `id = "lift"` of the manifest. The real crate writes `mod protocol { ironlark::declares!(); }`.
/// // `Entity`, `AtEnd`, `PlayedAnimation` and `Result` come from the `prelude`.
/// async fn lift_load(crane: Entity) -> Result<PlayedAnimation> {
///     // The animation plays one time. The `crane` keeps the last frame until a stop.
///     crane.play_animation(protocol::animation::Lift, AtEnd::Stay).await
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtEnd {
    /// The play stops, and the animation below it shows again.
    Finish,
    /// The play starts again from the first frame until a stop.
    Loop,
    /// The body keeps the last frame until a stop.
    Stay,
}

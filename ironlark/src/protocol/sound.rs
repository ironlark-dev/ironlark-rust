//! A sound's declaration, and the two ways a play is handed one.

use crate::error::Result;
use crate::ids::SoundId;

/// A declared sound: one name, and the session id it answers to.
///
/// A sound is a file, not traffic, so it declares nothing in a mod's
/// `protocol.proto` and carries no payload type. It is declared in `mod.toml`
/// as a `[[declares.sound]]` block, `id = "slam"`, `file.path = "slam.wav"`,
/// and one of these is minted per block into a `sound` module beside the mod's own declarations. The
/// convention is a file named `protocol.rs`, which is why a real crate reaches
/// the item as `protocol::sound::Slam`.
///
/// The file behind the name sits beside `mod.toml`, `slam.wav` for `slam`, as
/// a `.wav` or an `.ogg`. Both realms play it:
/// [`server::audio::play`](crate::server::audio::play) reaches every
/// participant, [`client::audio::play`](crate::client::audio::play) this
/// machine alone, and both take the minted item directly.
///
/// ```
/// use ironlark::server::prelude::*;
/// # use ironlark::protocol::SoundSpec;
/// # mod sound {
/// #     #[derive(Clone, Copy)] pub struct Slam;
/// # }
/// # impl SoundSpec for sound::Slam {
/// #     const NAME: &'static str = "slam";
/// # }
/// # impl ironlark::protocol::PlayableSound for sound::Slam {
/// #     fn source(self) -> ironlark::protocol::SoundSource {
/// #         ironlark::protocol::SoundSource::Lazy(|| {
/// #             ironlark::state! { static ID: Option<SoundId> = None; }
/// #             ironlark::protocol::resolve_sound_once(&ID, "slam")
/// #         })
/// #     }
/// # }
/// // The block `id = "slam"` makes the lines above that the page does not show.
/// // They are the item, its name, and the `State` value that keeps its `id` after the first
/// // look-up. `audio`, `SoundBus`, `SoundId` and `Result` come from the server `prelude`.
/// async fn slam_the_door() {
///     if let Err(e) = audio::play(sound::Slam, SoundBus::Effects).volume(0.8).await {
///         log::warn!("the slam was not heard: {e}");
///     }
/// }
/// ```
///
/// # What refuses
///
/// [`NotDeclared`](crate::ErrorKind::NotDeclared) at the first play, when
/// the manifest that shipped does not declare [`NAME`](Self::NAME). The
/// compile-time check reads the manifest in the source tree; the session checks
/// the one that shipped with the mod.
pub trait SoundSpec: Copy + 'static {
    /// Its declared name.
    const NAME: &'static str;
}

/// What a play takes as its sound, in either realm.
///
/// There is one verb for playing a sound and two ways a mod can be holding
/// one. A sound of its own arrives as the item minted from its manifest,
/// `sound::Slam` from the block `id = "slam"`. That item carries its own name, so
/// the compiler checks it and the resolve happens once, on the first play.
/// Another mod's sound cannot arrive that way: this mod's manifest does not
/// list what another mod ships, so there is no item to mint, and the name is
/// settled at run time by [`resolve::sound`](crate::server::resolve::sound) or
/// its client twin [`resolve::sound`](crate::client::resolve::sound), which
/// answer a [`SoundId`].
///
/// This trait is what lets both reach one play rather than splitting it into
/// two verbs differing only in how the sound was named. The sound items of
/// `declares!` and [`SoundId`] have this trait. An author does not write it.
///
/// It sits in this realm-neutral module because a sound belongs to no realm. A
/// server half's play reaches every participant and a client half's reaches one
/// machine, while what may be played, and how it is named, is the same on both.
///
/// ```
/// // This line imports `SoundBus`, `SoundId`, `audio` and `resolve`. `protocol` is
/// // a part of this mod. In it, the `[[declares.sound]]` block `id = "slam"` of the
/// // manifest makes `sound::Slam`.
/// use ironlark::server::prelude::*;
/// # mod protocol { pub mod sound {
/// #     #[derive(Clone, Copy)] pub struct Slam;
/// #     impl ironlark::protocol::SoundSpec for Slam {
/// #         const NAME: &'static str = "slam";
/// #     }
/// #     impl ironlark::protocol::PlayableSound for Slam {
/// #         fn source(self) -> ironlark::protocol::SoundSource {
/// #             ironlark::protocol::SoundSource::Lazy(|| {
/// #                 ironlark::state! {
/// #                     static ID: Option<ironlark::SoundId> = None;
/// #                 }
/// #                 ironlark::protocol::resolve_sound_once(&ID, "slam")
/// #             })
/// #         }
/// #     }
/// # } }
///
/// // One verb, and two procedures to give it a sound. The first is the item that
/// // `declares!` made. The second is an `id` that `resolve` found for a name that
/// // this manifest does not know.
/// async fn slam_and_alarm() {
///     let _ = audio::play(protocol::sound::Slam, SoundBus::Effects).await;
///     if let Ok(id) = resolve::sound("author:mod/sound/alarm") {
///         let _ = audio::play(id, SoundBus::Effects).await;
///     }
/// }
/// ```
///
/// # What refuses
///
/// The trait only says which of the two forms the caller holds. A name no mod
/// declares refuses at the resolve or at the first play, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared).
pub trait PlayableSound: Copy {
    /// Which of the two it is. Generated, not written by hand.
    #[doc(hidden)]
    fn source(self) -> SoundSource;
}

/// How a [`PlayableSound`] reaches its id. Not a surface an author names.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum SoundSource {
    /// Already resolved.
    Ready(SoundId),
    /// Resolved on first use, behind the spec's own cell.
    Lazy(fn() -> Result<SoundId>),
}

impl PlayableSound for SoundId {
    fn source(self) -> SoundSource {
        SoundSource::Ready(self)
    }
}

/// The `id` that [`PlayableSound::source`] of `declares!` gives: from `cell`, or from the
/// host at the first use.
///
/// The cell is a [`State`](crate::State), which is where this crate already
/// carries the single-threaded-guest reasoning, so a sound needs no second one.
#[doc(hidden)]
pub fn resolve_sound_once(
    cell: &crate::State<Option<SoundId>>,
    name: &'static str,
) -> Result<SoundId> {
    crate::protocol::resolved::resolve_once(cell, || crate::shared::resolve::sound(name))
}

/// What a generated hook dispatch does with an id it has no function for: warn
/// once, because a hook the host dispatches and this half does not carry is a
/// load-time disagreement rather than something to report per press.
#[doc(hidden)]
pub fn unrouted_hook(hook: u32) {
    crate::state! {
        static WARNED: bool = false;
    }
    if !WARNED.get() {
        WARNED.set(true);
        log::warn!("no author hook answers hook id {hook}");
    }
}

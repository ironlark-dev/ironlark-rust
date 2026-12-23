//! One-shot sound playback. A sound is addressed by the item
//! [`declares!`](crate::declares) minted from the manifest, or by a
//! [`SoundId`](crate::SoundId) resolved at run time; a lane by the case that
//! names it. The call is a builder, so an option the author leaves alone never
//! costs a list to assemble.

use crate::HostOperation;
use crate::error::Result;
use crate::protocol::{PlayableSound, SoundSource};
use core::future::IntoFuture;

/// The mixing lane a sound plays on.
///
/// The lane is a claim about what kind of sound this is, and it is the whole of
/// what a mod says about how the sound is mixed. Every listening machine keeps
/// one gain per lane, so a player who turns a lane down turns down every sound
/// on it and nothing on the others. A door slamming is something that happened
/// in the world and belongs on [`Effects`](SoundBus::Effects). A click
/// answering a player's own key press belongs on
/// [`Interface`](SoundBus::Interface), where turning it down silences interface
/// noise and leaves the world audible.
///
/// A lane bounds how many sounds it carries at once on a listening machine, so
/// sounds sharing a lane compete for that ceiling, and one arriving at a full
/// lane is dropped there. A lane turned all the way down drops the sound the
/// same way. Neither decision comes back to the mod that played it.
///
/// It is the second argument of [`play`], and it belongs to no realm. Both
/// preludes carry it, and the same case means the same lane whether the sound
/// was played from [`server::audio`](crate::server::audio), where every
/// participant hears it, or from [`client::audio`](crate::client::audio), where
/// the machine running that half hears it alone. The half decides the reach,
/// the lane decides the mixing, and neither decides the other.
///
/// The set is closed and it is the whole set. Nothing here resolves and nothing
/// here refuses. A lane outside these four has no name to spell, so reaching
/// for one fails to compile instead of refusing once the session is already
/// running.
///
/// # What is not built
///
/// The host keeps a different voice channel, which no mod can use.
///
/// ```
/// // This line imports `SoundBus` and `audio`. `protocol` is a part of this mod with
/// // `ironlark::declares!("../mod.toml")` in it. It makes `sound::Slam` from the
/// // `[[declares.sound]]` block `id = "slam"`.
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
/// // The `SoundBus` tells the type of the sound. Thus a player who decreases the volume of one
/// // `SoundBus` changes a type of sound, and not one mod.
/// async fn slam_the_door() {
///     if let Err(e) = audio::play(protocol::sound::Slam, SoundBus::Effects).await {
///         log::warn!("the slam was not heard: {e}");
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundBus {
    /// Something that happened in the world: a door, an impact, a footstep.
    Effects,
    /// The place itself — weather, a room tone, anything continuous rather
    /// than an event.
    Environment,
    /// Composed music, which a player commonly turns down on its own.
    Music,
    /// Feedback on this player's own act: the click that answers their key,
    /// the beep that says their request was refused.
    Interface,
}

/// Plays a sound once, heard at the same loudness wherever a listener stands.
///
/// Called from [`server::audio`](crate::server::audio), every participant
/// hears it. Called from [`client::audio`](crate::client::audio), this
/// machine alone hears it. Nothing fires until the returned [`Play`] is
/// awaited. Options chain onto it first, and an unset volume is full volume.
///
/// `sound` is the item [`declares!`](crate::declares) mints from the
/// manifest. For example, `sound::Slam` comes from the `[[declares.sound]]` block `id = "slam"`,
/// with the file that its `file.path` gives. The item gets its id one time, at the first play, and keeps
/// it, so a sound on a hot path costs one operation in the host
/// for the whole session. A [`SoundId`](crate::SoundId) from
/// [`resolve::sound`](crate::server::resolve::sound) is accepted in the same
/// position. That is how a mod plays a name it could not know while it
/// compiled, another mod's sound among them.
///
/// `bus` is the mixing lane, one of the four [`SoundBus`] cases. A player who
/// turns a lane down turns down everything on it.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `protocol` is a part of this mod with `ironlark::declares!("../mod.toml")` in
/// // it. It makes `sound::Slam` from the `[[declares.sound]]` block `id = "slam"`
/// // of the manifest.
/// async fn slam_the_door() {
///     if let Err(e) = audio::play(protocol::sound::Slam, SoundBus::Effects)
///         .volume(0.8)
///         .await
///     {
///         log::warn!("the slam was not heard: {e}");
///     }
/// }
/// ```
///
/// A name no mod declares, or an id the session no longer carries, refuses as
/// [`NotDeclared`](crate::ErrorKind::NotDeclared). The mod's playback
/// allowance spent, or a volume that is not a finite number, refuses as
/// [`Other`](crate::ErrorKind::Other). Another mod's sound is not a refusal,
/// and neither is any lane. Naming a foreign sound in full is how one mod
/// plays what another ships. `Ok` means accepted, NOT heard. Each listening
/// machine applies its own mute and bus limits, and a sound dropped there
/// never reaches the caller.
pub fn play(
    sound: impl PlayableSound,
    bus: SoundBus,
) -> Play<impl HostOperation<PlayInput, Output = Result<()>> + Copy> {
    Play {
        input: PlayInput {
            sound: sound.source(),
            bus,
            volume: None,
        },
        operation: play_sound,
    }
}

/// A sound settled but not yet played.
///
/// [`play`] returns one, and the await is what fires it. Nothing crosses into
/// the host before that, so a `Play` never awaited plays nothing. The
/// `must_use` warning catches the accidental case. Options chain on before
/// the await, cost nothing when left alone, and a new option arrives as a new
/// method, so a call that compiles keeps compiling.
///
/// Which half built it decides who hears it.
/// [`server::audio`](crate::server::audio) reaches every participant, and
/// [`client::audio`](crate::client::audio) reaches this machine alone. The
/// host runs the same checks on both. Awaiting answers a
/// [`Result`](crate::Result), and `Ok` means accepted, not heard. The
/// refusals are [`play`]'s subject.
///
/// It is `Copy`, so a settled shot can be held and fired when its moment
/// comes:
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `protocol` is a part of this mod with `ironlark::declares!("../mod.toml")` in
/// // it. It makes `sound::Slam` from the `[[declares.sound]]` block `id = "slam"`
/// // of the manifest.
/// async fn door_closes(latched: bool) {
///     // This line does not play the sound. It only keeps the sound and its values, until `.await`.
///     let slam = audio::play(protocol::sound::Slam, SoundBus::Effects).volume(0.8);
///     if latched {
///         if let Err(e) = slam.await {
///             log::warn!("the slam was not heard: {e}");
///         }
///     }
///     // When `latched` is `false`, the mod drops `slam`, and no data goes to the host.
/// }
/// ```
///
/// It is not a handle to a playing sound, because there is no such thing here.
/// A play is one shot. Nothing stops it, moves it or follows an entity with it.
#[must_use = "a playback fires when awaited"]
#[derive(Clone, Copy)]
pub struct Play<Op> {
    input: PlayInput,
    operation: Op,
}

#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct PlayInput {
    sound: SoundSource,
    bus: SoundBus,
    volume: Option<f32>,
}

impl<Op> Play<Op> {
    /// How loud, from 0.0 to 1.0. A finite value outside that range is clamped
    /// on each listening machine rather than refused. A value that is no
    /// number — a NaN, or an infinity — refuses the play at the caller and
    /// says which mod gave it. Unset means full volume.
    ///
    /// It scales this one sound. The bus gain and the player's own mute sit on
    /// top of it on every listening machine, so a quiet sound is a claim about
    /// this sound against its neighbours, never about how loud the player ends
    /// up hearing it.
    pub fn volume(mut self, volume: f32) -> Self {
        self.input.volume = Some(volume);
        self
    }
}

impl<Op: HostOperation<PlayInput>> IntoFuture for Play<Op> {
    type Output = Op::Output;
    type IntoFuture = Op::Future;

    fn into_future(self) -> Op::Future {
        self.operation.start(self.input)
    }
}

async fn play_sound(input: PlayInput) -> Result<()> {
    let sound = match input.sound {
        SoundSource::Ready(id) => id,
        SoundSource::Lazy(resolve) => resolve()?,
    };
    crate::host::audio::play(sound, input.bus, input.volume).await
}

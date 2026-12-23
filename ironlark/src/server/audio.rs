//! Sound, from the server half.
//!
//! The server realm's audio. What a server mod plays here, every
//! participant hears. The client realm's own
//! [`audio`](crate::client::audio) reaches this machine alone. The host
//! runs the same checks on both, so the half decides reach and nothing
//! else.
//!
//! One call reaches every connection. Feedback on one
//! player's own act — the click answering their key — belongs on the
//! client half, which crosses no network for it.
//!
//! # Where a sound comes from
//!
//! Every audio name in the example below starts in the mod's own
//! directory:
//!
//! - **The file.** A `.wav` or `.ogg` inside the mod, at the path its
//!   block names. Decoded at session start. A missing or malformed file is
//!   refused there, with the reason in the session log, not at play time.
//! - **The manifest.** `mod.toml` declares the sound in a
//!   `[[declares.sound]]` block: `id = "slam"`, `file.path = "slam.wav"`. The
//!   file alone is not enough.
//! - **The item.** The manifest's name is minted as `sound::Slam` into
//!   the module holding the mod's declarations. The convention is a file
//!   named `protocol.rs`, which is why the example reaches it as
//!   `protocol::sound::Slam`. It resolves its id once, on first play. The
//!   trait behind it is [`SoundSpec`](crate::protocol::SoundSpec).
//!
//! Another mod's sound — a name unknowable at compile time — is resolved
//! at run time with [`resolve::sound`](super::resolve::sound), and the
//! [`SoundId`](crate::SoundId) it returns is accepted wherever a minted
//! item is.
//!
//! The second argument is the mixing lane, one of the four
//! [`SoundBus`](crate::SoundBus) cases:
//! [`Effects`](crate::SoundBus::Effects) for what happened in the world,
//! [`Environment`](crate::SoundBus::Environment) for the place itself,
//! [`Music`](crate::SoundBus::Music), and
//! [`Interface`](crate::SoundBus::Interface) for feedback on the player's
//! own act. It is a case, not a name, so a lane that does not exist is a
//! compile error, not a refusal mid-session. A player who turns a lane
//! down turns down everything on it. Voice is absent deliberately. The
//! host writes voice, a mod does not.
//!
//! # Example
//!
//! A mod playing its declared sound when a player uses its entity. The page
//! of [`hooks!`](crate::server::hooks) tells the hook and its inputs.
//!
//! ```
//! use ironlark::server::prelude::*;
//! # mod protocol { pub mod sound {
//! #     #[derive(Clone, Copy)] pub struct Slam;
//! #     impl ironlark::protocol::SoundSpec for Slam {
//! #         const NAME: &'static str = "slam";
//! #     }
//! #     impl ironlark::protocol::PlayableSound for Slam {
//! #         fn source(self) -> ironlark::protocol::SoundSource {
//! #             ironlark::protocol::SoundSource::Lazy(|| {
//! #                 ironlark::state! {
//! #                     static ID: Option<ironlark::SoundId> = None;
//! #                 }
//! #                 ironlark::protocol::resolve_sound_once(&ID, "slam")
//! #             })
//! #         }
//! #     }
//! # } }
//! // In your mod, this line is `mod protocol { ironlark::declares!(); }`.
//! // The `mod.toml` file adjacent to the package contains these lines:
//! //
//! // `[[declares.sound]]`
//! // `id = "slam"`
//! // `file.path = "slam.wav"`
//! //
//! // The lines above that the page does not show make `sound::Slam` from the
//! // block. The code below uses it as `protocol::sound::Slam`.
//! ironlark::server::hooks!(on_interact);
//!
//! async fn on_interact(
//!     _ctx: Context,
//!     _player: Player,
//!     _target: Entity,
//!     _hit_point: Vec3,
//!     _distance: f32,
//! ) {
//!     // `audio::play` gets the sound and the `SoundBus`. You add the other values after it, and `.await` plays it.
//!     if let Err(e) = audio::play(protocol::sound::Slam, SoundBus::Effects)
//!         .volume(0.8)
//!         .await
//!     {
//!         // The engine did not play the sound. The result of `on_interact` does not change.
//!         log::warn!("the slam was not heard: {e}");
//!     }
//! }
//! ```
//!
//! # What refuses
//!
//! A name no mod declares, or an id the session no longer carries, is
//! [`NotDeclared`](crate::ErrorKind::NotDeclared). The rest read as
//! [`Other`](crate::ErrorKind::Other): the mod's playback allowance
//! spent, or a volume that is not a finite number. Another mod's sound is
//! not a refusal — naming it in full is how one mod plays what another
//! ships — and neither is any lane.
//!
//! `Ok` means accepted, NOT heard. Each listening machine applies its own
//! mute and bus limits, and a sound dropped there never reaches the
//! caller. A refusal is worth logging and rarely worth stopping for. Log
//! it and let the interaction stand.
//!
//! # What is not built
//!
//! A sound plays at one volume for each player. It has no position in the
//! world.

pub use crate::shared::audio::{Play, play};

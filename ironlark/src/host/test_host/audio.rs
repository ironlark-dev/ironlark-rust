use crate::error::Result;
use crate::ids::SoundId;
use crate::shared::audio::SoundBus;

pub(crate) async fn play(sound: SoundId, bus: SoundBus, volume: Option<f32>) -> Result<()> {
    crate::testing::record_play(sound, bus, volume);
    Ok(())
}

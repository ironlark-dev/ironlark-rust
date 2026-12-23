use crate::bindings::server::ironlark::host::audio as host;
use crate::bindings::server::ironlark::host::types::FieldValue;
use crate::error::{Error, Result};
use crate::ids::SoundId;
use crate::shared::audio::SoundBus;

impl From<SoundBus> for host::Bus {
    fn from(bus: SoundBus) -> Self {
        match bus {
            SoundBus::Effects => host::Bus::Effects,
            SoundBus::Environment => host::Bus::Environment,
            SoundBus::Music => host::Bus::Music,
            SoundBus::Interface => host::Bus::Interface,
        }
    }
}

/// The volume as a list of values with a name. With no volume, the host uses its default volume.
fn params(volume: Option<f32>) -> Vec<(String, FieldValue)> {
    match volume {
        Some(v) => vec![("volume".to_string(), FieldValue::Number(v))],
        None => Vec::new(),
    }
}

pub(crate) async fn play(sound: SoundId, bus: SoundBus, volume: Option<f32>) -> Result<()> {
    host::play(sound.number(), bus.into(), params(volume))
        .await
        .map_err(Error::from)
}

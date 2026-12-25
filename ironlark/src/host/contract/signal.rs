use crate::bindings::server::ironlark::host::{signal as host, signal_to};
use crate::error::{Error, Result};
use crate::ids::{SessionId, SignalId};
use crate::protocol::SignalSpec;

// The test host uses the type.
#[allow(clippy::extra_unused_type_parameters)]
pub(crate) fn signal<P: SignalSpec>(id: SignalId, bytes: &[u8]) -> Result<()> {
    host::signal(id.number(), bytes).map_err(Error::from)
}

// The test host uses the type.
#[allow(clippy::extra_unused_type_parameters)]
pub(crate) fn signal_to<P: SignalSpec>(to: SessionId, id: SignalId, bytes: &[u8]) -> Result<()> {
    signal_to::signal_to(to.into(), id.number(), bytes).map_err(Error::from)
}

/// Tells the host to send the signal to this mod. A second subscription to one signal does not change the result.
pub(crate) fn subscribe(id: SignalId, name: &str) -> Result<()> {
    host::subscribe(id.number()).map_err(|mut e| {
        e.message = format!("subscribing {name}: {}", e.message);
        Error::from(e)
    })
}

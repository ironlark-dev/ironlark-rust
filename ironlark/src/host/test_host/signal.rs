use crate::error::Result;
use crate::ids::{SessionId, SignalId};
use crate::protocol::SignalSpec;

pub(crate) fn signal<P: SignalSpec>(_id: SignalId, bytes: &[u8]) -> Result<()> {
    crate::testing::signal::<P>(None, bytes)
}

pub(crate) fn signal_to<P: SignalSpec>(to: SessionId, _id: SignalId, bytes: &[u8]) -> Result<()> {
    crate::testing::signal::<P>(Some(to), bytes)
}

pub(crate) fn subscribe(_id: SignalId, _name: &str) -> Result<()> {
    Ok(())
}

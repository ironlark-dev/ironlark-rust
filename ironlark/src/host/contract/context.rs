use crate::bindings::server::ironlark::host::event as host;
use crate::context::Cause;
use crate::error::Result;
use crate::ids::EventId;

pub(crate) fn cause_of(event: EventId) -> Result<Option<Cause>> {
    let cause = host::cause_of(event.into())?;
    Ok(cause.map(Cause::from))
}

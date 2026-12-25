use crate::context::Cause;
use crate::error::{Error, Result, code};
use crate::ids::EventId;

pub(crate) fn cause_of(_event: EventId) -> Result<Option<Cause>> {
    Err(Error::new(
        code::REFUSAL,
        "the native double holds no event; only a session answers about one".into(),
        Vec::new(),
    ))
}

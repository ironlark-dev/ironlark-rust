//! The numbers that the SDK gets from the host at the first use, and keeps for the session.
//!
//! Each get goes into the host, thus the SDK does it one time for each name. Each
//! type of number has its table, because a number does not tell its type.

use crate::State;
use crate::error::Result;
use crate::ids::{RequestId, SignalId, SourceId};
use std::collections::HashMap;

crate::state! {
    static SIGNALS: HashMap<&'static str, SignalId> = HashMap::new();
    static REQUESTS: HashMap<&'static str, RequestId> = HashMap::new();
    static OWN_SOURCE: Option<SourceId> = None;
}

pub(crate) fn signal(name: &'static str) -> Result<SignalId> {
    if let Some(id) = SIGNALS.with_borrow_mut(|held| held.get(name).copied()) {
        return Ok(id);
    }
    let id = crate::shared::resolve::signal(name)?;
    SIGNALS.with_borrow_mut(|held| held.insert(name, id));
    Ok(id)
}

pub(crate) fn request(name: &'static str) -> Result<RequestId> {
    if let Some(id) = REQUESTS.with_borrow_mut(|held| held.get(name).copied()) {
        return Ok(id);
    }
    let id = crate::shared::resolve::request(name)?;
    REQUESTS.with_borrow_mut(|held| held.insert(name, id));
    Ok(id)
}

pub(crate) fn own_source() -> Result<SourceId> {
    resolve_once(&OWN_SOURCE, crate::shared::resolve::own_source)
}

/// The value in `cell`, or the value of `resolve` at the first use, kept in `cell` for the next use.
pub(crate) fn resolve_once<T: Copy + 'static>(
    cell: &State<Option<T>>,
    resolve: impl FnOnce() -> Result<T>,
) -> Result<T> {
    if let Some(id) = cell.get() {
        return Ok(id);
    }
    let id = resolve()?;
    cell.set(Some(id));
    Ok(id)
}

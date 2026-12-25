use crate::error::Error;

/// The error of each operation that is possible only in a session.
pub(super) fn no_session() -> Error {
    Error::new(
        0,
        "world verbs need a session; run inside the host".into(),
        Vec::new(),
    )
}

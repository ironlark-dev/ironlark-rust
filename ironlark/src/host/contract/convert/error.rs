use crate::bindings::server::ironlark::host::types;
use crate::error::Error;

impl From<types::Error> for Error {
    fn from(error: types::Error) -> Self {
        Error::new(error.code, error.message, error.data)
    }
}

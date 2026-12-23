use crate::bindings::server::ironlark::host::spawn as host;
use crate::error::{Error, Result};

pub(crate) async fn enable_auto_spawn() -> Result<()> {
    host::enable_auto().await.map_err(Error::from)
}

pub(crate) async fn disable_auto_spawn() -> Result<()> {
    host::disable_auto().await.map_err(Error::from)
}

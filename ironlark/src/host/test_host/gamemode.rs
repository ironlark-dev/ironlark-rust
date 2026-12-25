use crate::error::Result;
use crate::testing::{SpawnCommand, record_spawn_command};

pub(crate) async fn enable_auto_spawn() -> Result<()> {
    record_spawn_command(SpawnCommand::EnableAuto);
    Ok(())
}

pub(crate) async fn disable_auto_spawn() -> Result<()> {
    record_spawn_command(SpawnCommand::DisableAuto);
    Ok(())
}

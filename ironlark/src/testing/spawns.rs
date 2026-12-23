//! The record of the spawn commands of a gamemode, for tests.

use std::cell::RefCell;

thread_local! {
    static SPAWN_COMMANDS: RefCell<Vec<SpawnCommand>> = const { RefCell::new(Vec::new()) };
}

/// One spawn command of a gamemode.
///
/// Each function of [`gamemode`](crate::server::gamemode) that a test starts
/// adds one value here. In a session, there is no such record: the command
/// goes to the host, and the host gives the result.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::testing::{SpawnCommand, block_on, take_spawn_commands};
///
/// // A gamemode does this in its `init` when it puts the players into bodies.
/// block_on(async {
///     let _ = gamemode::disable_auto_spawn().await;
/// });
///
/// assert_eq!(take_spawn_commands(), vec![SpawnCommand::DisableAuto]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnCommand {
    /// [`enable_auto_spawn`](crate::server::gamemode::enable_auto_spawn).
    EnableAuto,
    /// [`disable_auto_spawn`](crate::server::gamemode::disable_auto_spawn).
    DisableAuto,
}

pub(crate) fn record_spawn_command(command: SpawnCommand) {
    SPAWN_COMMANDS.with(|c| c.borrow_mut().push(command));
}

/// Gives the spawn commands of the code in the test, and removes them.
///
/// The commands are in the sequence of their functions. When the test uses
/// this function again, it gets only the subsequent commands.
///
/// A test sees only this record. Out of the engine there is no session, thus
/// no body comes into the world and no command gets an error. In a session, a
/// mod that is not the gamemode gets an error from the host.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::testing::{SpawnCommand, block_on, take_spawn_commands};
///
/// // A gamemode does this in its `init` when it puts the players into bodies.
/// block_on(async {
///     let _ = gamemode::disable_auto_spawn().await;
/// });
///
/// assert_eq!(take_spawn_commands(), vec![SpawnCommand::DisableAuto]);
/// ```
pub fn take_spawn_commands() -> Vec<SpawnCommand> {
    SPAWN_COMMANDS.with(|c| c.borrow_mut().drain(..).collect())
}

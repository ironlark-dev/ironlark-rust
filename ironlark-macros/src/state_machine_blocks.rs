//! The `[[declares.state-machine]]` blocks a manifest writes: each one a machine the mod moves
//! through its states.

use crate::blocks::{id_of, read_blocks};
use crate::manifest::key;
use crate::manifest::names::{NAME_RULE, is_declared_name};
use toml::de::{DeTable, DeValue};

/// One state machine block: its `id`, and its `states` in the order written.
pub(crate) struct StateMachineBlock {
    pub(crate) id: String,
    pub(crate) states: Vec<String>,
}

/// Every `[[declares.state-machine]]` of `declares`, in the order written; a block whose `id` or
/// `states` is missing, of the wrong shape or off the name rule is refused naming it.
pub(crate) fn state_machine_blocks(
    declares: &DeTable<'_>,
) -> Result<Vec<StateMachineBlock>, String> {
    read_blocks(declares, "state-machine", |fields| {
        let id = id_of(fields)?;
        if !is_declared_name(&id) {
            return Err(format!(
                "is not read: a state machine is named '{id}'; {NAME_RULE}"
            ));
        }
        let states = states_of(fields)?;
        if let Some(state) = states.iter().find(|state| !is_declared_name(state)) {
            return Err(format!(
                "is not read: state machine '{id}' has a state named '{state}'; {NAME_RULE}"
            ));
        }
        Ok(StateMachineBlock { id, states })
    })
}

/// The `states` a block writes, or the problem with them.
fn states_of(fields: &DeTable<'_>) -> Result<Vec<String>, String> {
    let write = "write `states = [\"<state>\", ...]`";
    let Some(DeValue::Array(states)) = key(fields, "states") else {
        return Err(format!("names no list of `states`; {write}"));
    };
    if states.is_empty() {
        return Err(format!("names no state; {write}"));
    }
    states
        .iter()
        .map(|state| match state.get_ref() {
            DeValue::String(state) => Ok(state.to_string()),
            _ => Err(format!("writes a state that is not a string; {write}")),
        })
        .collect()
}

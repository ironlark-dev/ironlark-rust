use super::no_session::no_session;
use crate::declared_component::ComponentFields;
use crate::entity_states::{AskedFields, RowsPart, StateRow};
use crate::error::Result;
use crate::ids::{StateId, StateMachineId};
use crate::protocol::MachineState;
use crate::server::entity::Entity;

pub(crate) async fn in_states<S: MachineState, F: ComponentFields>(
    _machine: StateMachineId,
    _states: &[StateId],
    _after: Option<Entity>,
    _row_fields: Option<&AskedFields>,
) -> Result<RowsPart<StateRow<S, F>>> {
    Err(no_session())
}

pub(crate) async fn state_row<S: MachineState, F: ComponentFields>(
    _entity: Entity,
    _machine: StateMachineId,
    _row_fields: Option<&AskedFields>,
) -> Result<Option<StateRow<S, F>>> {
    Err(no_session())
}

pub(crate) async fn enter_state_of_each(
    _entities: Vec<Entity>,
    _states: Vec<StateId>,
    _from: Vec<StateId>,
) -> Result<Vec<Result<StateId>>> {
    Err(no_session())
}

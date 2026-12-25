use crate::bindings::server::ironlark::host::entity_states as host;
use crate::declared_component::{ComponentFields, fields_from};
use crate::entity_states::host_rows::not_a_variant;
use crate::entity_states::{AskedFields, Ground, Landing, RowsPart, StateRow, Travel};
use crate::error::{Error, Result};
use crate::ids::{StateId, StateMachineId, Tick};
use crate::protocol::MachineState;
use crate::server::entity::{Entity, Value};

fn asked(row_fields: Option<&AskedFields>) -> Option<host::AskedFields> {
    row_fields.map(|row_fields| host::AskedFields {
        component: row_fields.component.number(),
        fields: row_fields.fields.to_vec(),
    })
}

fn state_of<S: MachineState>(state: u32) -> Result<S> {
    let state = StateId::new(state);
    S::from_state_id(state).ok_or_else(|| not_a_variant(state))
}

pub(crate) async fn in_states<S: MachineState, F: ComponentFields>(
    machine: StateMachineId,
    states: &[StateId],
    after: Option<Entity>,
    row_fields: Option<&AskedFields>,
) -> Result<RowsPart<StateRow<S, F>>> {
    let states = states.iter().map(|state| state.number()).collect();
    let rows = host::in_states(
        machine.number(),
        states,
        after.map(u64::from),
        asked(row_fields),
    )
    .await?;
    let host::StateRows {
        tick,
        entities,
        states,
        entered_tick,
        seconds_in_state,
        vertical_speed,
        horizontal_speed,
        travel,
        ground,
        landing,
        values,
    } = rows;
    let last = entities.last().copied().map(Entity::new);
    let mut states = states.into_iter();
    let mut entered_ticks = entered_tick.into_iter();
    let mut seconds = seconds_in_state.into_iter();
    let mut vertical_speeds = vertical_speed.into_iter();
    let mut horizontal_speeds = horizontal_speed.into_iter();
    let mut travels = travel.into_iter();
    let mut grounds = ground.into_iter();
    let mut landings = landing.into_iter();
    let mut values = values.into_iter().map(Value::from);
    let mut rows = Vec::with_capacity(entities.len());
    for entity in entities {
        let Some(state) = states.next() else { break };
        let Some(entered_tick) = entered_ticks.next() else {
            break;
        };
        let Some(seconds_in_state) = seconds.next() else {
            break;
        };
        let Some(vertical_speed) = vertical_speeds.next() else {
            break;
        };
        let Some(horizontal_speed) = horizontal_speeds.next() else {
            break;
        };
        let Some(travel) = travels.next() else { break };
        let Some(ground) = grounds.next() else { break };
        let Some(landing) = landings.next() else {
            break;
        };
        rows.push(StateRow {
            entity: Entity::new(entity),
            state: state_of(state)?,
            entered_tick: Tick::new(entered_tick),
            seconds_in_state,
            vertical_speed,
            horizontal_speed,
            travel: travel.into(),
            ground: ground.into(),
            landing: landing.map(Landing::from),
            fields: fields_from(&mut values)?,
        });
    }
    Ok(RowsPart {
        tick: Tick::new(tick),
        rows,
        last,
    })
}

pub(crate) async fn state_row<S: MachineState, F: ComponentFields>(
    entity: Entity,
    machine: StateMachineId,
    row_fields: Option<&AskedFields>,
) -> Result<Option<StateRow<S, F>>> {
    let row = host::row_of(entity.into(), machine.number(), asked(row_fields)).await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut values = row.values.into_iter().map(Value::from);
    Ok(Some(StateRow {
        entity,
        state: state_of(row.state)?,
        entered_tick: Tick::new(row.entered_tick),
        seconds_in_state: row.seconds_in_state,
        vertical_speed: row.vertical_speed,
        horizontal_speed: row.horizontal_speed,
        travel: row.travel.into(),
        ground: row.ground.into(),
        landing: row.landing.map(Landing::from),
        fields: fields_from(&mut values)?,
    }))
}

pub(crate) async fn enter_state_of_each(
    entities: Vec<Entity>,
    states: Vec<StateId>,
    from: Vec<StateId>,
) -> Result<Vec<Result<StateId>>> {
    let entities = entities.into_iter().map(u64::from).collect();
    let states = states.into_iter().map(StateId::number).collect();
    let from = from.into_iter().map(StateId::number).collect();
    let answers = host::enter_state_of_each(entities, states, from).await?;
    Ok(answers
        .into_iter()
        .map(|answer| answer.map(StateId::new).map_err(Error::from))
        .collect())
}

impl From<host::Travel> for Travel {
    fn from(travel: host::Travel) -> Self {
        match travel {
            host::Travel::Asked => Travel::Asked,
            host::Travel::NotAsked => Travel::NotAsked,
        }
    }
}

impl From<host::Ground> for Ground {
    fn from(ground: host::Ground) -> Self {
        match ground {
            host::Ground::Unmeasured => Ground::Unmeasured,
            host::Ground::On => Ground::On,
            host::Ground::Off(below_takeoff) => Ground::Off { below_takeoff },
        }
    }
}

impl From<host::Landing> for Landing {
    fn from(landing: host::Landing) -> Self {
        Landing {
            drop: landing.drop,
            speed: landing.speed,
            tick: Tick::new(landing.tick),
        }
    }
}

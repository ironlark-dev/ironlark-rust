use super::no_session::no_session;
use crate::error::Result;
use crate::ids::{
    AnimationId, ArchetypeId, ComponentId, ModelId, SessionId, SourceId, StateId, StateMachineId,
    Tick,
};
use crate::server::entity::{
    AtEnd, BodyModels, Entity, Facing, Field, PlayedAnimation, SpawnPoint,
};

pub(crate) async fn spawn(
    _archetype: ArchetypeId,
    _model: Option<ModelId>,
    _id: Option<&str>,
    _at: SpawnPoint,
) -> Result<Entity> {
    Err(no_session())
}

pub(crate) async fn set_facing(_entity: Entity, _facing: Facing) -> Result<()> {
    Err(no_session())
}

pub(crate) async fn play_animation(
    _entity: Entity,
    _animations: &[AnimationId],
    _at_end: AtEnd,
    _until: Vec<StateId>,
) -> Result<Tick> {
    Err(no_session())
}

pub(crate) async fn stop_animation(
    _entity: Entity,
    _played_by: SourceId,
    _start_tick: Tick,
) -> Result<()> {
    Err(no_session())
}

pub(crate) async fn animations(_entity: Entity) -> Result<Vec<PlayedAnimation>> {
    Err(no_session())
}

pub(crate) async fn show_model(_entity: Entity, _model: ModelId) -> Result<()> {
    Err(no_session())
}

pub(crate) async fn withdraw_model(
    _entity: Entity,
    _shown_by: SourceId,
    _model: ModelId,
) -> Result<()> {
    Err(no_session())
}

pub(crate) async fn current_model(_entity: Entity) -> Result<ModelId> {
    Err(no_session())
}

pub(crate) async fn models(_entity: Entity) -> Result<BodyModels> {
    Err(no_session())
}

pub(crate) async fn enter_state(_entity: Entity, _state: StateId) -> Result<StateId> {
    Err(no_session())
}

pub(crate) async fn current_state(
    _entity: Entity,
    _machine: StateMachineId,
) -> Result<Option<StateId>> {
    Err(no_session())
}

pub(crate) async fn despawn(_entity: Entity) -> Result<()> {
    Err(no_session())
}

pub(crate) async fn set_component(
    _entity: Entity,
    _component: ComponentId,
    _fields: impl IntoIterator<Item = Field>,
) -> Result<()> {
    Err(no_session())
}

pub(crate) async fn get_component(
    _entity: Entity,
    _component: ComponentId,
    _fields: impl IntoIterator<Item = u32>,
) -> Result<Vec<Field>> {
    Err(no_session())
}

pub(crate) async fn part(_entity: Entity, _path: &str) -> Result<Entity> {
    Err(no_session())
}

pub(crate) async fn set_id(_entity: Entity, _id: &str) -> Result<()> {
    Err(no_session())
}

pub(crate) async fn id(_entity: Entity) -> Result<Option<String>> {
    Err(no_session())
}

pub(crate) fn find(_id: &str) -> Result<Vec<Entity>> {
    Err(no_session())
}

pub(crate) fn by_id(_id: &str) -> Result<Option<Entity>> {
    Err(no_session())
}

pub(crate) async fn control(_session: SessionId, _body: Entity) -> Result<()> {
    Err(no_session())
}

pub(crate) async fn release(_session: SessionId) -> Result<()> {
    Err(no_session())
}

use super::pages::{Page, all_pages};
use crate::bindings::server::ironlark::host::entity as host;
use crate::bindings::server::ironlark::host::entity_reads;
use crate::error::{Error, Result};
use crate::ids::{
    AnimationId, ArchetypeId, ComponentId, ModelId, SessionId, SourceId, StateId, StateMachineId,
    Tick,
};
use crate::server::entity::{
    AtEnd, BodyModels, Entity, Facing, Field, PlayedAnimation, ShownModel, SpawnPoint,
};

pub(crate) async fn spawn(
    archetype: ArchetypeId,
    model: Option<ModelId>,
    id: Option<&str>,
    at: SpawnPoint,
) -> Result<Entity> {
    let plan = host::SpawnPlan::new(archetype.number(), at.into());
    if let Some(model) = model {
        plan.model(model.number());
    }
    if let Some(id) = id {
        plan.id(id);
    }
    let entity = host::spawn(plan).await?;
    Ok(Entity::new(entity))
}

pub(crate) async fn set_facing(entity: Entity, facing: Facing) -> Result<()> {
    let facing = match facing {
        Facing::View => host::Facing::View,
        Facing::Travel => host::Facing::Travel,
    };
    host::set_facing(entity.into(), facing)
        .await
        .map_err(Error::from)
}

pub(crate) async fn play_animation(
    entity: Entity,
    animations: &[AnimationId],
    at_end: AtEnd,
    until: Vec<StateId>,
) -> Result<Tick> {
    let at_end = match at_end {
        AtEnd::Finish => host::AtEnd::Finish,
        AtEnd::Loop => host::AtEnd::Loop,
        AtEnd::Stay => host::AtEnd::Stay,
    };
    let animations = animations.iter().map(|id| id.number()).collect();
    let until = until.into_iter().map(StateId::number).collect();
    host::play_animation(entity.into(), animations, at_end, until)
        .await
        .map(Tick::new)
        .map_err(Error::from)
}

pub(crate) async fn stop_animation(
    entity: Entity,
    played_by: SourceId,
    start_tick: Tick,
) -> Result<()> {
    host::stop_animation(entity.into(), played_by.number(), start_tick.number())
        .await
        .map_err(Error::from)
}

pub(crate) async fn animations(entity: Entity) -> Result<Vec<PlayedAnimation>> {
    let plays = host::animations(entity.into()).await?;
    Ok(plays
        .into_iter()
        .map(|play| PlayedAnimation {
            body: entity,
            animations: play.animations.into_iter().map(AnimationId::new).collect(),
            played_by: SourceId::new(play.played_by),
            start_tick: Tick::new(play.start_tick),
        })
        .collect())
}

pub(crate) async fn show_model(entity: Entity, model: ModelId) -> Result<()> {
    host::show_model(entity.into(), model.number())
        .await
        .map_err(Error::from)
}

pub(crate) async fn withdraw_model(
    entity: Entity,
    shown_by: SourceId,
    model: ModelId,
) -> Result<()> {
    host::withdraw_model(entity.into(), shown_by.number(), model.number())
        .await
        .map_err(Error::from)
}

pub(crate) async fn current_model(entity: Entity) -> Result<ModelId> {
    host::current_model(entity.into())
        .await
        .map(ModelId::new)
        .map_err(Error::from)
}

pub(crate) async fn models(entity: Entity) -> Result<BodyModels> {
    let on_body = host::models(entity.into()).await?;
    Ok(BodyModels {
        own: ModelId::new(on_body.own),
        shown: on_body
            .shown
            .into_iter()
            .map(|shown| ShownModel {
                body: entity,
                model: ModelId::new(shown.model),
                shown_by: SourceId::new(shown.shown_by),
            })
            .collect(),
    })
}

pub(crate) async fn enter_state(entity: Entity, state: StateId) -> Result<StateId> {
    host::enter_state(entity.into(), state.number())
        .await
        .map(StateId::new)
        .map_err(Error::from)
}

pub(crate) async fn current_state(
    entity: Entity,
    machine: StateMachineId,
) -> Result<Option<StateId>> {
    host::current_state(entity.into(), machine.number())
        .await
        .map(|state| state.map(StateId::new))
        .map_err(Error::from)
}

pub(crate) async fn despawn(entity: Entity) -> Result<()> {
    host::despawn(entity.into()).await.map_err(Error::from)
}

pub(crate) async fn set_component(
    entity: Entity,
    component: ComponentId,
    fields: impl IntoIterator<Item = Field>,
) -> Result<()> {
    let fields = fields.into_iter().map(Field::into).collect();
    host::set_component(entity.into(), component.number(), fields)
        .await
        .map_err(Error::from)
}

pub(crate) async fn get_component(
    entity: Entity,
    component: ComponentId,
    fields: impl IntoIterator<Item = u32>,
) -> Result<Vec<Field>> {
    let ids: Vec<u32> = fields.into_iter().collect();
    let fields = entity_reads::get_component(entity.into(), component.number(), ids).await?;
    Ok(fields.into_iter().map(Field::from).collect())
}

pub(crate) async fn part(entity: Entity, path: &str) -> Result<Entity> {
    let part = host::part(entity.into(), path.to_string()).await?;
    Ok(Entity::new(part))
}

pub(crate) async fn set_id(entity: Entity, id: &str) -> Result<()> {
    host::set_id(entity.into(), id.to_string())
        .await
        .map_err(Error::from)
}

pub(crate) async fn id(entity: Entity) -> Result<Option<String>> {
    host::id(entity.into()).await.map_err(Error::from)
}

pub(crate) fn find(id: &str) -> Result<Vec<Entity>> {
    all_pages(|resume: &Option<String>| {
        let page = host::find(id, resume.as_deref())?;
        Ok::<_, Error>(Page {
            items: page.entities.into_iter().map(Entity::new),
            resume: page.resume,
        })
    })
}

pub(crate) fn by_id(id: &str) -> Result<Option<Entity>> {
    let entity = host::by_id(id)?;
    Ok(entity.map(Entity::new))
}

pub(crate) async fn control(session: SessionId, body: Entity) -> Result<()> {
    host::control(session.into(), body.into())
        .await
        .map_err(Error::from)
}

pub(crate) async fn release(session: SessionId) -> Result<()> {
    host::release(session.into()).await.map_err(Error::from)
}

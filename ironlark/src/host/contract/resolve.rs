use crate::bindings::server::ironlark::host::resolve as host;
use crate::error::Result;
use crate::ids::{
    AnimationId, ArchetypeId, ComponentId, FieldId, ModelId, RequestId, SignalId, SoundId,
    SourceId, StateId, StateMachineId,
};

pub(crate) fn signal(name: &str) -> Result<SignalId> {
    Ok(SignalId::new(host::signal(name)?))
}

pub(crate) fn request(name: &str) -> Result<RequestId> {
    Ok(RequestId::new(host::request(name)?))
}

pub(crate) fn sound(name: &str) -> Result<SoundId> {
    Ok(SoundId::new(host::sound(name)?))
}

pub(crate) fn model(name: &str) -> Result<ModelId> {
    Ok(ModelId::new(host::model(name)?))
}

pub(crate) fn animation(name: &str) -> Result<AnimationId> {
    Ok(AnimationId::new(host::animation(name)?))
}

pub(crate) fn archetype(name: &str) -> Result<ArchetypeId> {
    Ok(ArchetypeId::new(host::archetype(name)?))
}

pub(crate) fn state_machine(name: &str) -> Result<StateMachineId> {
    Ok(StateMachineId::new(host::state_machine(name)?))
}

pub(crate) fn state(state_machine: StateMachineId, name: &str) -> Result<StateId> {
    Ok(StateId::new(host::state(state_machine.number(), name)?))
}

pub(crate) fn component(name: &str) -> Result<ComponentId> {
    Ok(ComponentId::new(host::component(name)?))
}

pub(crate) fn field(component: ComponentId, path: &str) -> Result<FieldId> {
    Ok(FieldId::new(host::field(component.number(), path)?))
}

pub(crate) fn source(name: &str) -> Result<SourceId> {
    Ok(SourceId::new(host::source(name)?))
}

pub(crate) fn own_source() -> Result<SourceId> {
    Ok(SourceId::new(host::own_source()?))
}

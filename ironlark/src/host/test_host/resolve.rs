use crate::error::Result;
use crate::ids::{
    AnimationId, ArchetypeId, ComponentId, FieldId, ModelId, RequestId, SignalId, SoundId,
    SourceId, StateId, StateMachineId,
};
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static TABLES: RefCell<HashMap<(&'static str, String), u32>> =
        RefCell::new(HashMap::new());
    static NEXT: RefCell<u32> = const { RefCell::new(1) };
}

fn resolve(kind: &'static str, name: &str) -> Result<u32> {
    TABLES.with(|t| {
        let mut t = t.borrow_mut();
        if let Some(id) = t.get(&(kind, name.to_string())) {
            return Ok(*id);
        }
        let id = NEXT.with(|n| {
            let mut n = n.borrow_mut();
            let id = *n;
            *n += 1;
            id
        });
        t.insert((kind, name.to_string()), id);
        Ok(id)
    })
}

pub(crate) fn signal(name: &str) -> Result<SignalId> {
    resolve("signal", name).map(SignalId::new)
}

pub(crate) fn request(name: &str) -> Result<RequestId> {
    resolve("request", name).map(RequestId::new)
}

pub(crate) fn sound(name: &str) -> Result<SoundId> {
    resolve("sound", name).map(SoundId::new)
}

pub(crate) fn model(name: &str) -> Result<ModelId> {
    resolve("model", name).map(ModelId::new)
}

pub(crate) fn animation(name: &str) -> Result<AnimationId> {
    resolve("animation", name).map(AnimationId::new)
}

pub(crate) fn archetype(name: &str) -> Result<ArchetypeId> {
    resolve("archetype", name).map(ArchetypeId::new)
}

pub(crate) fn state_machine(name: &str) -> Result<StateMachineId> {
    resolve("state-machine", name).map(StateMachineId::new)
}

pub(crate) fn state(state_machine: StateMachineId, name: &str) -> Result<StateId> {
    resolve("state", &format!("{state_machine}/{name}")).map(StateId::new)
}

pub(crate) fn component(name: &str) -> Result<ComponentId> {
    resolve("component", name).map(ComponentId::new)
}

pub(crate) fn field(component: ComponentId, path: &str) -> Result<FieldId> {
    resolve("field", &format!("{component}/{path}")).map(FieldId::new)
}

pub(crate) fn source(name: &str) -> Result<SourceId> {
    resolve("source", name).map(SourceId::new)
}

/// A number that no name of a different mod gets.
pub(crate) fn own_source() -> Result<SourceId> {
    resolve("own-source", "").map(SourceId::new)
}

use std::rc::Rc;

use crate::Entity;
use crate::declared_component::{ComponentFields, DeclaredComponent};
use crate::error::{Error, Result};
use crate::ids::{ComponentId, StateId, Tick};

/// The component whose fields a read gets, and the number of each field.
// The test host does not read the fields.
#[allow(dead_code)]
pub(crate) struct AskedFields {
    pub(crate) component: ComponentId,
    pub(crate) fields: Rc<[u32]>,
}

impl AskedFields {
    pub(super) fn of<C: DeclaredComponent>(component: C) -> Result<Self> {
        Ok(Self {
            component: component.id()?,
            fields: C::Fields::field_ids()?,
        })
    }
}

/// One part of a read, as the host answered it.
pub(crate) struct RowsPart<R> {
    pub(crate) tick: Tick,
    pub(crate) rows: Vec<R>,
    /// The entity of the last row, which the next part starts after.
    pub(crate) last: Option<Entity>,
}

pub(crate) fn not_a_variant(state: StateId) -> Error {
    Error::new(
        0,
        format!("the host answered state {state}, which this type has no variant for"),
        Vec::new(),
    )
}

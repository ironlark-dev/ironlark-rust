use crate::bindings::server::ironlark::host::types;
use crate::ids::{EventId, ProfileId, UserId};

impl From<types::Uuid> for UserId {
    fn from(id: types::Uuid) -> Self {
        Self {
            high: id.high,
            low: id.low,
        }
    }
}

impl From<UserId> for types::Uuid {
    fn from(id: UserId) -> Self {
        types::Uuid {
            high: id.high,
            low: id.low,
        }
    }
}

impl From<types::Uuid> for ProfileId {
    fn from(id: types::Uuid) -> Self {
        Self {
            high: id.high,
            low: id.low,
        }
    }
}

impl From<types::Uuid> for EventId {
    fn from(id: types::Uuid) -> Self {
        Self {
            high: id.high,
            low: id.low,
        }
    }
}

impl From<EventId> for types::Uuid {
    fn from(id: EventId) -> Self {
        types::Uuid {
            high: id.high,
            low: id.low,
        }
    }
}

use crate::bindings::server::ironlark::host::types;
use crate::context::{Cause, Context};
use crate::ids::{SessionId, SourceId, Tick};

impl From<types::Context> for Context {
    fn from(context: types::Context) -> Self {
        Context {
            id: context.id.into(),
            raised_at: Tick::new(context.raised_at),
            now: Tick::new(context.now),
        }
    }
}

impl From<types::Cause> for Cause {
    fn from(cause: types::Cause) -> Self {
        match cause {
            types::Cause::Engine => Cause::Engine,
            types::Cause::Player(s) => Cause::Player(SessionId::new(s)),
            types::Cause::Mod(s) => Cause::Mod(SourceId::new(s)),
            types::Cause::Operator => Cause::Operator,
            types::Cause::Platform => Cause::Platform,
        }
    }
}

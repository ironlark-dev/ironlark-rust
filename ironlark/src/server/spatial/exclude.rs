use crate::server::entity::Entity;

/// The items that a `raycast` or a shape goes through.
#[derive(Clone, Copy)]
pub(crate) enum Exclude<'a> {
    Entities(&'a [Entity]),
    EveryEntity,
}

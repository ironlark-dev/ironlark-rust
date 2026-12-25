//! The stated content: the models and rig-specs a test's session declares.

use std::cell::RefCell;

use crate::shared::content::{Model, RigSpec};

thread_local! {
    static MODELS: RefCell<Vec<Model>> = const { RefCell::new(Vec::new()) };
    static RIG_SPECS: RefCell<Vec<RigSpec>> = const { RefCell::new(Vec::new()) };
}

/// States the models the session's mods declare, for
/// [`content::models`](crate::server::content::models) to answer on the build
/// machine.
///
/// A session fills its own table from every enabled mod's manifest. On the
/// build machine there is no session, so a test writes the list a mod should
/// see, in the order a session hands it: by [`id`](Model::id). Stating it again
/// replaces it, and a cell a mod already filled from the old list keeps it.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::testing::set_models;
///
/// set_models(vec![Model {
///     id: ModelId::new(1),
///     name: "author:mod/model/hat".to_string(),
///     rig_spec: RigSpecId::new(1),
///     declared_by: SourceId::new(1),
/// }]);
/// assert_eq!(content::models().len(), 1);
/// ```
pub fn set_models(models: Vec<Model>) {
    MODELS.with(|held| *held.borrow_mut() = models);
}

/// States the rig-specs of the test's session, for
/// [`content::rig_specs`](crate::server::content::rig_specs) to answer on the
/// build machine.
///
/// The list a session hands a mod holds every declared rig-spec by name and the
/// own skeleton of each model file that maps onto none, without a name. A test
/// states the ones its mod reads, by [`id`](RigSpec::id); stating it again
/// replaces it.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::testing::set_rig_specs;
///
/// set_rig_specs(vec![RigSpec { id: RigSpecId::new(1), name: None }]);
/// assert!(content::rig_specs().iter().all(|rig_spec| rig_spec.name.is_none()));
/// ```
pub fn set_rig_specs(rig_specs: Vec<RigSpec>) {
    RIG_SPECS.with(|held| *held.borrow_mut() = rig_specs);
}

pub(crate) fn stated_models() -> Vec<Model> {
    MODELS.with(|held| held.borrow().clone())
}

pub(crate) fn stated_rig_specs() -> Vec<RigSpec> {
    RIG_SPECS.with(|held| held.borrow().clone())
}

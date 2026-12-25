use crate::shared::content::{Model, RigSpec};

pub(crate) fn models() -> Vec<Model> {
    crate::testing::stated_models()
}

pub(crate) fn rig_specs() -> Vec<RigSpec> {
    crate::testing::stated_rig_specs()
}

use super::pages::{Page, all_pages};
use crate::bindings::server::ironlark::host::content as host;
use crate::ids::{ModelId, RigSpecId, SourceId};
use crate::shared::content::{Model, RigSpec};
use core::convert::Infallible;

pub(crate) fn models() -> Vec<Model> {
    let Ok(all) = all_pages(|resume: &Option<u32>| {
        let page = host::models(*resume);
        Ok::<_, Infallible>(Page {
            items: page.models.into_iter().map(|model| Model {
                id: ModelId::new(model.id),
                name: model.name,
                rig_spec: RigSpecId::new(model.rig_spec),
                declared_by: SourceId::new(model.declared_by),
            }),
            resume: page.resume,
        })
    });
    all
}

pub(crate) fn rig_specs() -> Vec<RigSpec> {
    let Ok(all) = all_pages(|resume: &Option<u32>| {
        let page = host::rig_specs(*resume);
        Ok::<_, Infallible>(Page {
            items: page.rig_specs.into_iter().map(|rig_spec| RigSpec {
                id: RigSpecId::new(rig_spec.id),
                name: rig_spec.name,
            }),
            resume: page.resume,
        })
    });
    all
}

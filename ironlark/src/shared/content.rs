//! What the session's mods declare, as plain records both realms read from one
//! table.

use crate::ids::{ModelId, RigSpecId, SourceId};

/// A model a body can show this session, with the facts a mod matches on.
///
/// [`content::models`](crate::server::content::models) answers one of these
/// for every model any enabled mod declares, whichever mod that is. Its
/// [`id`](Model::id) is what [`Entity::show_model`](crate::Entity::show_model)
/// takes, and its [`rig_spec`](Model::rig_spec) says which bodies it fits:
/// those whose own model has the same one. A model points at its rig-spec by
/// number; the rig-spec's own record, with its name, is in the list
/// [`content::rig_specs`](crate::server::content::rig_specs) answers.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // The models that a different mod gives, found by the mod that declared them.
/// fn brought_by(models: &[Model], author: SourceId) -> Vec<ModelId> {
///     models
///         .iter()
///         .filter(|model| model.declared_by == author)
///         .map(|model| model.id)
///         .collect()
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    /// The model's number on this peer, the one
    /// [`Entity::show_model`](crate::Entity::show_model) takes.
    pub id: ModelId,
    /// `author:mod/model/<id>`, the same on every peer: what a client half
    /// sends its server half to name a model.
    pub name: String,
    /// The rig-spec its file maps onto; two models with an equal one fit the
    /// same bodies.
    pub rig_spec: RigSpecId,
    /// The mod whose `[[declares.model]]` block declares it.
    pub declared_by: SourceId,
}

/// A rig-spec of this session: a skeleton standard a mod declares, or the own
/// skeleton of one model file.
///
/// [`content::rig_specs`](crate::server::content::rig_specs) answers one of
/// these for every rig-spec, and every [`Model`] names one by its
/// [`id`](RigSpec::id). A declared rig-spec carries its name, which is the same
/// on every peer. A file that maps onto no declared rig-spec is its own: it has
/// no name, and only the models declared on that same file share it.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // The rig that a name identifies, or `None` if no mod declares it.
/// fn named(rig_specs: &[RigSpec], name: &str) -> Option<RigSpecId> {
///     rig_specs
///         .iter()
///         .find(|rig_spec| rig_spec.name.as_deref() == Some(name))
///         .map(|rig_spec| rig_spec.id)
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RigSpec {
    /// The rig-spec's number on this peer, the one a [`Model`] points at.
    pub id: RigSpecId,
    /// `author:mod/rig-spec/<id>` for a declared rig-spec; none for a file's own
    /// skeleton.
    pub name: Option<String>,
}

/// Every model a body can show this session, from every enabled mod, in
/// [`id`](Model::id) order.
///
/// Each [`Model`] carries its rig-spec and the mod that declared it, so a mod
/// finds what fits a body, or what one mod brings, by matching in its own code.
/// The answer is fixed before any mod code runs: a file that did not load, and
/// a model naming a rig-spec its file has no skeleton for, are never in it. It
/// changes only when the session drops a mod, which takes its models out. Ask
/// once and keep the answer in a [`State`](crate::State) cell.
///
/// Both realms have it. The numbers are this peer's own and the
/// [`name`](Model::name) is the same everywhere, so a menu on the player's
/// machine sends its server half a name, not an id.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::testing::set_models;
///
/// ironlark::state! {
///     static MODELS: Vec<Model> = content::models();
/// }
///
/// // The model after `from` in the list of models with the same rig. If there is none, the first model.
/// fn next_model(from: ModelId) -> Option<ModelId> {
///     MODELS.with_borrow_mut(|models| {
///         let rig_spec = models.iter().find(|model| model.id == from)?.rig_spec;
///         let fits = || models.iter().filter(move |model| model.rig_spec == rig_spec);
///         let after = fits().skip_while(|model| model.id != from).nth(1);
///         after.or(fits().next()).map(|model| model.id)
///     })
/// }
///
/// let model = |id, rig_spec| Model {
///     id: ModelId::new(id),
///     name: format!("author:mod/model/m{id}"),
///     rig_spec: RigSpecId::new(rig_spec),
///     declared_by: SourceId::new(1),
/// };
/// set_models(vec![model(1, 1), model(2, 2), model(3, 1)]);
/// assert_eq!(next_model(ModelId::new(1)), Some(ModelId::new(3)));
/// assert_eq!(next_model(ModelId::new(3)), Some(ModelId::new(1)));
/// ```
///
/// # Nothing refuses
///
/// An empty list is a session whose mods declare no model a body can show.
///
/// # What it costs
///
/// One crossing into the host for every 256 models, each copying its name.
/// Nothing waits for the world, and nothing is cached on this side, so a call
/// per press is a full copy per press.
///
/// # On the build machine
///
/// The answer is what the test stated with
/// [`set_models`](crate::testing::set_models), and an empty list until it
/// states something.
pub fn models() -> Vec<Model> {
    crate::host::content::models()
}

/// Every rig-spec of this session, in [`id`](RigSpec::id) order: the ones the
/// enabled mods declare, then the own skeleton of each model file that maps
/// onto none.
///
/// A [`Model`] names its rig-spec by number; this list is where that number
/// gets its name, and where a mod finds the number of a rig-spec it knows by
/// name. Like [`models`] it is fixed before any mod code runs, so ask once
/// and keep it.
///
/// ```
/// use ironlark::server::prelude::*;
/// use ironlark::testing::set_rig_specs;
///
/// // The text that a log line or a menu shows for the rig of a model.
/// fn label(model: &Model) -> String {
///     let rig_specs = content::rig_specs();
///     match rig_specs.iter().find(|rig_spec| rig_spec.id == model.rig_spec) {
///         Some(RigSpec { name: Some(name), .. }) => name.clone(),
///         _ => format!("the own skeleton of {}", model.name),
///     }
/// }
///
/// set_rig_specs(vec![RigSpec {
///     id: RigSpecId::new(1),
///     name: Some("author:std/rig-spec/humanoid".to_string()),
/// }]);
/// let hat = Model {
///     id: ModelId::new(4),
///     name: "author:mod/model/hat".to_string(),
///     rig_spec: RigSpecId::new(1),
///     declared_by: SourceId::new(2),
/// };
/// assert_eq!(label(&hat), "author:std/rig-spec/humanoid");
/// ```
///
/// # Nothing refuses
///
/// An empty list is a session whose mods declare no rig-spec and no model.
///
/// # On the build machine
///
/// The answer is what the test stated with
/// [`set_rig_specs`](crate::testing::set_rig_specs), and an empty list until
/// it states something.
pub fn rig_specs() -> Vec<RigSpec> {
    crate::host::content::rig_specs()
}

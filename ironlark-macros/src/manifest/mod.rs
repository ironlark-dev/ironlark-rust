//! Reading a mod's `mod.toml` once, holding it to the forms, the key sets and the name rule the
//! game holds it to, so a mistake fails the build and not the load.
//!
//! Communication is not here. A signal and a request live on the payload's own
//! schema, read by [`crate::protocol`].

mod ground;
mod keys;
pub(crate) mod names;
mod old_forms;
#[cfg(test)]
mod tests;

use crate::blocks::ids;
use crate::component_blocks::{ComponentBlock, component_blocks};
use crate::hooks::declared::Half;
use crate::state_machine_blocks::{StateMachineBlock, state_machine_blocks};
use syn::LitStr;
use toml::de::{DeTable, DeValue};

/// The position of the manifest when a half gives no path: in the folder of the mod, one level
/// above the half.
pub(crate) const MANIFEST: &str = "../mod.toml";

/// What the macros mint from a manifest, each list in the order its blocks are written.
pub(crate) struct Manifest {
    /// The `id` of each `[[declares.sound]]`.
    pub(crate) sounds: Vec<String>,
    /// The `id` of each `[[declares.archetype]]`.
    pub(crate) archetypes: Vec<String>,
    /// The `id` of each `[[declares.model]]`.
    pub(crate) models: Vec<String>,
    /// The `id` of each `[[declares.animation]]`.
    pub(crate) animations: Vec<String>,
    /// Each `[[declares.state-machine]]`, with its states.
    pub(crate) state_machines: Vec<StateMachineBlock>,
    /// Each `[[declares.component]]`, with its fields.
    pub(crate) components: Vec<ComponentBlock>,
    /// `[declares.client]`, absent when the half has no section.
    pub(crate) client: Option<Half>,
}

/// Reads the manifest named by `lit`, resolved against the directory holding
/// the `Cargo.toml` of the crate being built.
pub(crate) fn read_manifest(lit: &LitStr) -> syn::Result<Manifest> {
    let directory = std::env::var("CARGO_MANIFEST_DIR").map_err(|_| {
        syn::Error::new(lit.span(), "CARGO_MANIFEST_DIR is unset; build with cargo")
    })?;
    let path = std::path::Path::new(&directory).join(lit.value());
    let text = std::fs::read_to_string(&path).map_err(|cause| {
        syn::Error::new(
            lit.span(),
            format!("cannot read {}: {cause}", path.display()),
        )
    })?;
    read(&text).map_err(|cause| syn::Error::new(lit.span(), format!("{}: {cause}", lit.value())))
}

/// Reads the `text` of a manifest, or gives the first error in it.
pub(crate) fn read(text: &str) -> Result<Manifest, String> {
    let table = DeTable::parse(text).map_err(|cause| format!("not valid TOML: {cause}"))?;
    let manifest = table.get_ref();
    if let Some(refusal) = old_forms::found(manifest) {
        return Err(refusal);
    }
    keys::check(manifest)?;
    let Some(DeValue::Table(declares)) = key(manifest, "declares") else {
        return Ok(Manifest {
            sounds: Vec::new(),
            archetypes: Vec::new(),
            models: Vec::new(),
            animations: Vec::new(),
            state_machines: Vec::new(),
            components: Vec::new(),
            client: None,
        });
    };
    ground::check(declares)?;
    ids(declares, "rig-spec", "a rig-spec")?;
    ids(declares, "bone-map", "a bone map")?;
    half(declares, "server")?;
    Ok(Manifest {
        sounds: ids(declares, "sound", "a sound")?,
        archetypes: ids(declares, "archetype", "an archetype")?,
        models: ids(declares, "model", "a model")?,
        animations: ids(declares, "animation", "an animation")?,
        state_machines: state_machine_blocks(declares)?,
        components: component_blocks(declares)?,
        client: half(declares, "client")?,
    })
}

fn half(declares: &DeTable<'_>, name: &str) -> Result<Option<Half>, String> {
    match key(declares, name) {
        Some(DeValue::Table(section)) => Half::read(section, name).map(Some),
        _ => Ok(None),
    }
}

/// One key of a TOML table. The parse keeps its spans, so a key is a borrowed
/// pair rather than a lookup in a map.
pub(crate) fn key<'a>(table: &'a DeTable<'a>, name: &str) -> Option<&'a DeValue<'a>> {
    table
        .iter()
        .find(|(written, _)| written.get_ref() == name)
        .map(|(_, value)| value.get_ref())
}

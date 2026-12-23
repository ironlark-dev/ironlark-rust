//! The input hooks of one `[declares.<half>]` section.

use super::realm::server_names;
use crate::manifest::key;
use crate::manifest::names::{NAME_RULE, is_declared_name};
use toml::de::{DeTable, DeValue};

const INPUT_HOOKS: &str = "input-hooks";

/// The input hooks of a half, in the sequence of their names. The position of a hook in this
/// sequence is its number. The engine makes the same numbers from the same file.
pub(crate) struct Half {
    hooks: Vec<InputHook>,
}

pub(crate) struct InputHook {
    pub(crate) name: String,
    pub(crate) handler: String,
}

impl Half {
    pub(crate) fn read(section: &DeTable<'_>, half: &str) -> Result<Self, String> {
        let mut hooks = input_hooks(section, half)?;
        hooks.sort_by(|first, second| first.name.cmp(&second.name));
        for (index, hook) in hooks.iter().enumerate() {
            if hooks[..index].iter().any(|held| held.name == hook.name) {
                return Err(format!(
                    "[declares.{half}] declares the input hook '{}' twice; a hook is one entry \
                     point",
                    hook.name
                ));
            }
        }
        Ok(Self { hooks })
    }

    pub(crate) fn input(&self) -> impl Iterator<Item = &InputHook> {
        self.hooks.iter()
    }

    pub(crate) fn declares(&self, handler: &str) -> Option<&InputHook> {
        self.hooks.iter().find(|hook| hook.handler == handler)
    }
}

fn input_hooks(section: &DeTable<'_>, half: &str) -> Result<Vec<InputHook>, String> {
    let Some(value) = key(section, INPUT_HOOKS) else {
        return Ok(Vec::new());
    };
    let write = "{ id = \"<name>\", default-bindings = [...] }, bindings optional";
    let DeValue::Array(records) = value else {
        return Err(format!(
            "{INPUT_HOOKS} under [declares.{half}] is a list of records: {write}"
        ));
    };
    let mut hooks = Vec::with_capacity(records.len());
    for record in records.iter() {
        let DeValue::Table(fields) = record.get_ref() else {
            return Err(format!(
                "an entry of {INPUT_HOOKS} under [declares.{half}] is a record: {write}"
            ));
        };
        let Some(DeValue::String(id)) = key(fields, "id") else {
            return Err(format!(
                "a record of {INPUT_HOOKS} under [declares.{half}] names no `id`: {write}"
            ));
        };
        if half == "server" {
            return Err(format!(
                "declares.{half} declares the input hook '{id}', which only a client half can be \
                 reached by; move it to [declares.client]"
            ));
        }
        if id.contains('_') {
            return Err(format!(
                "declares.{half} declares the input hook '{id}'; ids are written with '-': \
                 '{}', and the handler stays '{id}'",
                id.replace('_', "-")
            ));
        }
        if !is_declared_name(id) {
            return Err(format!(
                "declares.{half} declares the input hook '{id}'; {NAME_RULE}"
            ));
        }
        let handler = id.replace('-', "_");
        if server_names().any(|name| name == handler) {
            return Err(format!(
                "declares.{half} declares the input hook '{id}', which shadows the engine hook \
                 '{handler}'; give it another id"
            ));
        }
        hooks.push(InputHook {
            name: id.to_string(),
            handler,
        });
    }
    Ok(hooks)
}

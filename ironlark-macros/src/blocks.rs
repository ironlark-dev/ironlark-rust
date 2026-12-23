//! The `[[declares.<kind>]]` blocks of a manifest, each read into what the macro mints from it.

use crate::manifest::key;
use crate::manifest::names::{NAME_RULE, is_declared_name};
use toml::de::{DeTable, DeValue};

/// Every `[[declares.<kind>]]` block of `declares`, in the order written, each read by `read`;
/// a block `read` refuses is refused naming the block and the line to write.
pub(crate) fn read_blocks<T>(
    declares: &DeTable<'_>,
    kind: &str,
    read: impl Fn(&DeTable<'_>) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let Some(DeValue::Array(blocks)) = key(declares, kind) else {
        return Ok(Vec::new());
    };
    let mut read_blocks = Vec::with_capacity(blocks.len());
    for (position, block) in blocks.iter().enumerate() {
        let problem = match block.get_ref() {
            DeValue::Table(fields) => match read(fields) {
                Ok(read) => {
                    read_blocks.push(read);
                    continue;
                }
                Err(problem) => problem,
            },
            _ => "is not a table".to_string(),
        };
        return Err(format!(
            "[[declares.{kind}]] block {} {problem}",
            position + 1
        ));
    }
    Ok(read_blocks)
}

/// The `id` of every `[[declares.<kind>]]` block, each held to the name rule; `named` is how a
/// refusal names one of the kind: `a sound`.
pub(crate) fn ids(declares: &DeTable<'_>, kind: &str, named: &str) -> Result<Vec<String>, String> {
    read_blocks(declares, kind, |fields| {
        let id = id_of(fields)?;
        if !is_declared_name(&id) {
            return Err(format!("is not read: {named} is named '{id}'; {NAME_RULE}"));
        }
        Ok(id)
    })
}

/// The `id` a block writes, or the problem with it.
pub(crate) fn id_of(fields: &DeTable<'_>) -> Result<String, String> {
    match key(fields, "id") {
        Some(DeValue::String(id)) => Ok(id.to_string()),
        Some(_) => Err("writes an `id` that is not a string; write `id = \"<name>\"`".to_string()),
        None => Err("names no `id`; write `id = \"<name>\"`".to_string()),
    }
}

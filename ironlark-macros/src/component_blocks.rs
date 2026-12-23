//! The `[[declares.component]]` blocks a manifest writes: each a set of fields with start values.

use crate::blocks::{id_of, read_blocks};
use crate::component_rules;
use crate::manifest::key;
use toml::de::{DeTable, DeValue};

/// One component block: its `id`, and its fields in the sequence of the manifest.
pub(crate) struct ComponentBlock {
    pub(crate) id: String,
    pub(crate) fields: Vec<FieldBlock>,
    /// The lines of the `///` comment above a block in code. A manifest block has none.
    pub(crate) docs: Vec<String>,
}

/// One field: its `id` and the value it starts at, which gives its type.
pub(crate) struct FieldBlock {
    pub(crate) id: String,
    pub(crate) start: Start,
    /// The lines of the `///` comment above a field in code. A manifest field has none.
    pub(crate) docs: Vec<String>,
}

/// The start value of a field, of one of the six types.
pub(crate) enum Start {
    Number(f32),
    Boolean(bool),
    Text(String),
    Vec3([f32; 3]),
    Quat([f32; 4]),
    Rgba([f32; 4]),
}

/// All the `[[declares.component]]` blocks of `declares`, in the sequence of the manifest. The
/// error message gives the name of a bad block or field.
pub(crate) fn component_blocks(declares: &DeTable<'_>) -> Result<Vec<ComponentBlock>, String> {
    read_blocks(declares, "component", |fields| {
        let id = id_of(fields)?;
        component_rules::component_id(&id).map_err(|problem| format!("is not read: {problem}"))?;
        let write = "write `fields = [{ id = \"<field>\", value = <value> }]`";
        let Some(DeValue::Array(written)) = key(fields, "fields") else {
            return Err(format!("'{id}' names no list of `fields`; {write}"));
        };
        component_rules::field_count(&id, written.len())
            .map_err(|problem| format!("{problem}; {write}"))?;
        let mut read: Vec<FieldBlock> = Vec::with_capacity(written.len());
        for field in written {
            let DeValue::Table(field) = field.get_ref() else {
                return Err(format!(
                    "'{id}' writes a field that is not a table; {write}"
                ));
            };
            let field = field_block(field).map_err(|problem| format!("'{id}' {problem}"))?;
            if read.iter().any(|held| held.id == field.id) {
                return Err(format!("'{id}' writes the field '{}' twice", field.id));
            }
            read.push(field);
        }
        Ok(ComponentBlock {
            id,
            fields: read,
            docs: Vec::new(),
        })
    })
}

fn field_block(fields: &DeTable<'_>) -> Result<FieldBlock, String> {
    let id = id_of(fields).map_err(|problem| format!("has a field that {problem}"))?;
    component_rules::field_id(&id).map_err(|problem| format!("has a field: {problem}"))?;
    let Some(value) = key(fields, "value") else {
        return Err(format!("has the field '{id}' with no `value`"));
    };
    let written_type = match key(fields, "type") {
        Some(DeValue::String(written)) => Some(written.as_ref()),
        Some(_) => {
            return Err(format!(
                "has the field '{id}' with a `type` that is not a word"
            ));
        }
        None => None,
    };
    let start = start_of(value, written_type)
        .map_err(|problem| format!("has the field '{id}' whose value {problem}"))?;
    Ok(FieldBlock {
        id,
        start,
        docs: Vec::new(),
    })
}

fn start_of(value: &DeValue<'_>, written_type: Option<&str>) -> Result<Start, String> {
    let start = match (value, written_type) {
        (DeValue::Integer(_) | DeValue::Float(_), None | Some("number")) => {
            number(value).map(Start::Number)
        }
        (DeValue::Boolean(flag), None | Some("boolean")) => Some(Start::Boolean(*flag)),
        (DeValue::String(text), None | Some("text")) => {
            component_rules::text(text)?;
            Some(Start::Text(text.to_string()))
        }
        (DeValue::Array(_), None | Some("vec3")) => numbers(value).map(Start::Vec3),
        (DeValue::Array(_), Some("quat")) => numbers(value).map(Start::Quat),
        (DeValue::Array(_), Some("rgba")) => numbers(value).map(Start::Rgba),
        _ => None,
    };
    start.ok_or_else(|| {
        "has no type; write a number that a 32-bit number holds with no change, true or false, \
         a text, a list of three numbers, or a list of four numbers with type = \"quat\" or \
         type = \"rgba\""
            .to_string()
    })
}

fn number(value: &DeValue<'_>) -> Option<f32> {
    match value {
        DeValue::Integer(whole) => {
            component_rules::whole_number(i64::from_str_radix(whole.as_str(), whole.radix()).ok()?)
        }
        DeValue::Float(float) => component_rules::decimal_number(float.as_str().parse().ok()?),
        _ => None,
    }
}

fn numbers<const N: usize>(value: &DeValue<'_>) -> Option<[f32; N]> {
    let DeValue::Array(items) = value else {
        return None;
    };
    if items.len() != N {
        return None;
    }
    let mut read = [0.0; N];
    for (slot, item) in read.iter_mut().zip(items.iter()) {
        *slot = number(item.get_ref())?;
    }
    Some(read)
}

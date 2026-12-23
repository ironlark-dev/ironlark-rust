//! The rules of the engine for a declared component, for a manifest block and for a code block.

use crate::manifest::names::{NAME_RULE, is_declared_name};
use unicode_width::UnicodeWidthChar;

const ENGINE_COMPONENTS: [&str; 3] = ["transform", "material", "label"];

/// The most fields one component holds.
pub(crate) const MOST_FIELDS: usize = 64;

const TEXT_BYTE_CAP: usize = 256;

/// An error when `id` cannot be the `id` of a declared component.
pub(crate) fn component_id(id: &str) -> Result<(), String> {
    if !is_declared_name(id) {
        return Err(format!("a component is named '{id}'; {NAME_RULE}"));
    }
    if ENGINE_COMPONENTS.contains(&id) {
        return Err(format!(
            "a component is named '{id}', which is the name of a component the engine gives; \
             choose another id"
        ));
    }
    Ok(())
}

/// An error when `id` cannot be the `id` of a field.
pub(crate) fn field_id(id: &str) -> Result<(), String> {
    if is_declared_name(id) {
        Ok(())
    } else {
        Err(format!("a field is named '{id}'; {NAME_RULE}"))
    }
}

/// An error when a component of `id` has `count` fields, which is not 1 to [`MOST_FIELDS`].
pub(crate) fn field_count(id: &str, count: usize) -> Result<(), String> {
    match count {
        0 => Err(format!("'{id}' names no field")),
        1..=MOST_FIELDS => Ok(()),
        _ => Err(format!(
            "'{id}' names {count} fields; a component holds at most {MOST_FIELDS}"
        )),
    }
}

/// `whole` as a 32-bit number, when that number has the same value.
pub(crate) fn whole_number(whole: i64) -> Option<f32> {
    let read = whole as f32;
    (read as i64 == whole).then_some(read)
}

/// `read` as a 32-bit number, when that number has a usual value.
pub(crate) fn decimal_number(read: f64) -> Option<f32> {
    let read = read as f32;
    read.is_finite().then_some(read)
}

/// An error when the text `text` breaks a rule of each text value.
pub(crate) fn text(text: &str) -> Result<(), String> {
    if text.len() > TEXT_BYTE_CAP {
        return Err(format!(
            "is a text of {} bytes; a text holds at most {TEXT_BYTE_CAP} bytes",
            text.len()
        ));
    }
    if text.chars().any(char::is_control) {
        return Err("is a text with a control character, such as a new line".to_string());
    }
    if !text.is_empty() && !text.chars().any(is_visible) {
        return Err("is a text with no visible character".to_string());
    }
    Ok(())
}

fn is_visible(character: char) -> bool {
    !character.is_whitespace() && character.width().unwrap_or(0) > 0
}

//! The `ground` group of an archetype, held to the rules of the engine for its numbers.

use crate::blocks::read_blocks;
use crate::manifest::key;
use toml::de::{DeTable, DeValue};

/// The speed where a body starts to move, as a part of its height for each second.
const STARTS_MOVING_ABOVE_SHARE: f32 = 0.2 / 1.8;
/// The speed where a body stops, as a part of its height for each second.
const STOPS_MOVING_BELOW_SHARE: f32 = 0.1 / 1.8;

const REQUIRED: [&str; 6] = [
    "speed",
    "acceleration",
    "turn-speed",
    "jump-height",
    "step-height",
    "slope-limit",
];
const AMOUNTS: [&str; 9] = [
    "speed",
    "acceleration",
    "braking",
    "turn-speed",
    "jump-height",
    "step-height",
    "slope-limit",
    "moving-above",
    "still-below",
];
const FACTORS: [&str; 2] = ["backward-factor", "sideways-factor"];

/// An error for the first `ground` group of `declares` that the engine does not accept.
pub(super) fn check(declares: &DeTable<'_>) -> Result<(), String> {
    read_blocks(declares, "archetype", check_archetype).map(drop)
}

fn check_archetype(archetype: &DeTable<'_>) -> Result<(), String> {
    let Some(ground) = key(archetype, "ground") else {
        return Ok(());
    };
    let id = match key(archetype, "id") {
        Some(DeValue::String(id)) => id.as_ref(),
        _ => "",
    };
    let DeValue::Table(ground) = ground else {
        return Err(format!("archetype '{id}' writes ground as no table"));
    };
    let missing: Vec<String> = REQUIRED
        .iter()
        .filter(|name| key(ground, name).is_none())
        .map(|name| format!("ground.{name}"))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "archetype '{id}' writes a ground group without {}; a ground group writes every key \
             but braking, the factors, moving-above and still-below",
            missing.join(", ")
        ));
    }
    for name in AMOUNTS {
        if let Some(written) = number_of(id, ground, name)? {
            amount(id, name, written)?;
        }
    }
    for name in FACTORS {
        if let Some(written) = number_of(id, ground, name)? {
            amount(id, name, written)?;
            if written > 1.0 {
                return Err(format!(
                    "archetype '{id}' writes ground.{name} = {written}, above 1; a factor is a \
                     share of speed, from 0 to 1"
                ));
            }
        }
    }
    moving_bounds(id, ground, shape_height(archetype))
}

/// The number at `name` of `ground`, as the engine reads it into 32 bits.
fn number_of(id: &str, ground: &DeTable<'_>, name: &str) -> Result<Option<f32>, String> {
    let Some(written) = key(ground, name) else {
        return Ok(None);
    };
    number(written)
        .map(Some)
        .ok_or_else(|| format!("archetype '{id}' writes ground.{name} as no number"))
}

fn number(written: &DeValue<'_>) -> Option<f32> {
    match written {
        DeValue::Integer(whole) => i64::from_str_radix(whole.as_str(), whole.radix())
            .ok()
            .map(|whole| whole as f32),
        DeValue::Float(float) => float.as_str().parse::<f64>().ok().map(|read| read as f32),
        _ => None,
    }
}

fn amount(id: &str, name: &str, written: f32) -> Result<(), String> {
    if !written.is_finite() {
        return Err(format!(
            "archetype '{id}' writes ground.{name} as no finite number; write a number of zero or \
             more"
        ));
    }
    if written < 0.0 {
        return Err(format!(
            "archetype '{id}' writes ground.{name} = {written}, below zero; write a number of \
             zero or more"
        ));
    }
    Ok(())
}

/// An error when the body stops above the speed where it starts to move. A speed that is not
/// written comes from `height`, as the engine makes it.
fn moving_bounds(id: &str, ground: &DeTable<'_>, height: Option<f32>) -> Result<(), String> {
    let moving_above = number_of(id, ground, "moving-above")?;
    let still_below = number_of(id, ground, "still-below")?;
    let (moving_above, still_below) = match (height, moving_above, still_below) {
        (Some(height), moving_above, still_below) => (
            moving_above.unwrap_or(height * STARTS_MOVING_ABOVE_SHARE),
            still_below.unwrap_or(height * STOPS_MOVING_BELOW_SHARE),
        ),
        (None, Some(moving_above), Some(still_below)) => (moving_above, still_below),
        (None, _, _) => return Ok(()),
    };
    if still_below > moving_above {
        return Err(format!(
            "archetype '{id}' stops moving below {still_below} m/s and starts above \
             {moving_above} m/s; ground.still-below must not be above ground.moving-above, and a \
             bound left out is a share of the body's height"
        ));
    }
    Ok(())
}

/// The height of the shape of `archetype`, calculated as the engine calculates it.
fn shape_height(archetype: &DeTable<'_>) -> Option<f32> {
    let Some(DeValue::Table(shape)) = key(archetype, "shape") else {
        return None;
    };
    let dimension = |name: &str| key(shape, name).and_then(number);
    let half_height = match key(shape, "kind") {
        Some(DeValue::String(kind)) => match kind.as_ref() {
            "box" => match key(shape, "size") {
                Some(DeValue::Array(size)) => size.get(1).and_then(|y| number(y.get_ref()))? * 0.5,
                _ => return None,
            },
            "sphere" => dimension("radius")?,
            "capsule" => {
                let radius = dimension("radius")?;
                (dimension("height")? - 2.0 * radius) * 0.5 + radius
            }
            "cylinder" => dimension("height")? * 0.5,
            _ => return None,
        },
        _ => return None,
    };
    Some(half_height * 2.0)
}

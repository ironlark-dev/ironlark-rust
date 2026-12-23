//! The keys that each table and record of a manifest can have. A different key is a compile error.

use toml::de::{DeTable, DeValue};

/// What a key holds, as far as the key sets go.
enum Holds {
    Value,
    Table(&'static [Key]),
    Records(&'static [Key]),
}

/// One key a table or record may write.
struct Key {
    name: &'static str,
    holds: Holds,
}

const fn value(name: &'static str) -> Key {
    Key {
        name,
        holds: Holds::Value,
    }
}

const fn table(name: &'static str, keys: &'static [Key]) -> Key {
    Key {
        name,
        holds: Holds::Table(keys),
    }
}

const fn records(name: &'static str, keys: &'static [Key]) -> Key {
    Key {
        name,
        holds: Holds::Records(keys),
    }
}

const MANIFEST: &[Key] = &[
    table("mod", MOD),
    records("needs", NEEDS),
    table("declares", DECLARES),
];
const MOD: &[Key] = &[
    value("version"),
    value("kind"),
    value("description"),
    value("roles"),
    value("body-permissions"),
];
const NEEDS: &[Key] = &[value("mod"), value("version")];
const DECLARES: &[Key] = &[
    records("sound", SOUND),
    records("model", MODEL),
    records("animation", ANIMATION),
    records("rig-spec", RIG_SPEC),
    records("bone-map", BONE_MAP),
    records("state-machine", STATE_MACHINE),
    records("component", COMPONENT),
    records("archetype", ARCHETYPE),
    table("server", HALF),
    table("client", HALF),
];
const FILE: &[Key] = &[value("path")];
const BONES: &[Key] = &[value("bone"), value("original")];
const SOUND: &[Key] = &[value("id"), table("file", FILE)];
const MODEL: &[Key] = &[
    value("id"),
    table("file", FILE),
    value("rig-spec"),
    value("bone-map"),
    records("bones", BONES),
    records("bone-shapes", BONE_SHAPES),
    records("springs", SPRINGS),
];
const BONE_SHAPES: &[Key] = &[value("bone"), value("radius")];
const SPRINGS: &[Key] = &[
    value("chains"),
    value("stiffness"),
    value("damping"),
    value("air-drag"),
    value("gravity-factor"),
    value("radius"),
    table("limit", LIMIT),
];
const LIMIT: &[Key] = &[
    value("back"),
    value("front"),
    value("right"),
    value("left"),
    value("down"),
    value("up"),
];
const ANIMATION: &[Key] = &[
    value("id"),
    table("file", &[value("path"), value("animation")]),
    value("rig-spec"),
    value("bone-map"),
    records("bones", BONES),
    value("velocity-forward"),
];
const RIG_SPEC: &[Key] = &[
    value("id"),
    table("file", FILE),
    value("required-bones"),
    value("bones-touching-ground"),
];
const BONE_MAP: &[Key] = &[
    value("id"),
    value("rig-spec"),
    value("bone-map"),
    records("bones", BONES),
];
const STATE_MACHINE: &[Key] = &[
    value("id"),
    value("states"),
    value("starts-in"),
    table("inside", &[value("state-machine"), value("state")]),
    records("transitions", &[value("from"), value("to")]),
];
const COMPONENT: &[Key] = &[
    value("id"),
    records("fields", &[value("id"), value("value"), value("type")]),
];
const ARCHETYPE: &[Key] = &[
    value("id"),
    value("model"),
    table(
        "shape",
        &[
            value("kind"),
            value("size"),
            value("radius"),
            value("height"),
        ],
    ),
    value("visible"),
    table("material", &[value("color")]),
    value("replication"),
    value("interact"),
    value("contact"),
    value("solid"),
    value("state-machines"),
    records(
        "engine-events",
        &[value("event"), value("from"), value("to")],
    ),
    records(
        "state-animations",
        &[value("states"), value("animations"), value("at-end")],
    ),
    table("ground", GROUND),
    records("held-inputs", &[value("input"), value("to")]),
    records(
        "move-animations",
        &[value("from"), value("to"), value("animations")],
    ),
    records(
        "start-values",
        &[value("component"), value("field"), value("value")],
    ),
    records(
        "state-factors",
        &[
            value("states"),
            value("speed"),
            value("acceleration"),
            value("braking"),
            value("turn-speed"),
            value("jump-height"),
            value("height"),
        ],
    ),
];
const GROUND: &[Key] = &[
    value("speed"),
    value("acceleration"),
    value("braking"),
    value("turn-speed"),
    value("jump-height"),
    value("step-height"),
    value("slope-limit"),
    value("backward-factor"),
    value("sideways-factor"),
    value("moving-above"),
    value("still-below"),
];
const HALF: &[Key] = &[records(
    "input-hooks",
    &[value("id"), value("default-bindings")],
)];

/// Refuses the first key of `manifest` outside the set its table or record holds.
pub(super) fn check(manifest: &DeTable<'_>) -> Result<(), String> {
    check_table(manifest, MANIFEST, "the manifest")
}

fn check_table(written: &DeTable<'_>, keys: &[Key], at: &str) -> Result<(), String> {
    for (name, held) in written.iter() {
        let name = name.get_ref();
        let Some(known) = keys.iter().find(|known| known.name == name) else {
            let set: Vec<String> = keys
                .iter()
                .map(|known| format!("`{}`", known.name))
                .collect();
            return Err(format!(
                "{at} writes `{name}`, which is no key of it; it holds {}",
                set.join(", ")
            ));
        };
        match (&known.holds, held.get_ref()) {
            (Holds::Table(inner), DeValue::Table(table)) => {
                check_table(table, inner, &within(at, name))?;
            }
            (Holds::Records(inner), DeValue::Array(items)) => {
                for (position, item) in items.iter().enumerate() {
                    if let DeValue::Table(record) = item.get_ref() {
                        check_table(record, inner, &record_at(at, name, position, record))?;
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// Where a nested table is, as a refusal names it.
fn within(at: &str, name: &str) -> String {
    match at {
        "the manifest" => format!("[{name}]"),
        _ => format!("{at}, {name}"),
    }
}

/// Where one record of a list is, as a refusal names it: a block by its `id` (`[[declares.model]] 'boat'`), a
/// spring by its bones (`..., the spring on Antenna_1`), any other record by its place (`block 2`).
fn record_at(at: &str, name: &str, position: usize, record: &DeTable<'_>) -> String {
    let id = match record.get("id").map(|id| id.get_ref()) {
        Some(DeValue::String(id)) => Some(format!("'{id}'")),
        _ => None,
    };
    let bones: Option<Vec<&str>> = match record.get("chains").map(|chains| chains.get_ref()) {
        Some(DeValue::Array(chains)) => chains
            .iter()
            .map(|bone| match bone.get_ref() {
                DeValue::String(bone) => Some(&**bone),
                _ => None,
            })
            .collect(),
        _ => None,
    };
    let number = position + 1;
    match (at, id, bones) {
        ("the manifest", Some(id), _) => format!("[[{name}]] {id}"),
        ("the manifest", None, _) => format!("[[{name}]] block {number}"),
        ("[declares]", Some(id), _) => format!("[[declares.{name}]] {id}"),
        ("[declares]", None, _) => format!("[[declares.{name}]] block {number}"),
        (_, _, Some(bones)) if !bones.is_empty() => {
            format!("{at}, the spring on {}", bones.join(", "))
        }
        _ => format!("{at}, {name} record {number}"),
    }
}

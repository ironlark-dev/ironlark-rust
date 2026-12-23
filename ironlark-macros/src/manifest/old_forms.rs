//! Keys and tables that a manifest cannot have. The message for each one gives the key or table
//! to write.

use super::key;
use toml::de::{DeTable, DeValue};

/// The first key or table in `manifest` that is not correct, with its message.
pub(super) fn found(manifest: &DeTable<'_>) -> Option<String> {
    if matches!(key(manifest, "needs"), Some(DeValue::Table(_))) {
        return Some(
            "[needs] is a table of the old form; needs are [[needs]] blocks, one per needed mod: \
             mod = \"<author>:<mod>\", version = \"<range>\""
                .to_string(),
        );
    }
    let Some(DeValue::Table(declares)) = key(manifest, "declares") else {
        return None;
    };
    declares_key(declares)
        .or_else(|| blocks(declares, "model").find_map(model))
        .or_else(|| blocks(declares, "model").find_map(spring_record))
        .or_else(|| blocks(declares, "model").find_map(|block| mapping(block, "model")))
        .or_else(|| blocks(declares, "animation").find_map(|block| mapping(block, "animation")))
        .or_else(|| blocks(declares, "rig-spec").find_map(rig_spec))
        .or_else(|| blocks(declares, "archetype").find_map(capsule_length))
        .or_else(|| {
            ["server", "client"]
                .into_iter()
                .find_map(|half| hooks(declares, half))
        })
}

/// A key directly in `[declares]` that is correct only in a different table.
fn declares_key(declares: &DeTable<'_>) -> Option<String> {
    let moved = [
        (
            "roles",
            "roles sits under [declares]; it is a key of [mod] now: roles = [...]",
        ),
        (
            "body-rows",
            "body-rows sits under [declares]; it is body-permissions = [...] in [mod] now, the \
             decoration rows the mod may write on bodies",
        ),
        (
            "sounds",
            "declares.sounds is a list of names; each sound is a [[declares.sound]] block with \
             id = \"<name>\" and file.path = \"<path>\"",
        ),
        (
            "channels",
            "declares.channels no longer declares anything: a signal is a message in the mod's \
             protocol.proto carrying `option (ironlark.signal)`",
        ),
        (
            "methods",
            "declares.methods no longer declares anything: a request is an `rpc` inside \
             `service Server` in the mod's protocol.proto",
        ),
        (
            "actions",
            "declares.actions no longer declares anything: an input is a record in input-hooks \
             under [declares.client]: { id = \"<name>\", default-bindings = [...] }",
        ),
    ];
    moved
        .into_iter()
        .find(|(name, _)| key(declares, name).is_some())
        .map(|(_, refusal)| refusal.to_string())
}

/// Every `[[declares.<kind>]]` block written as a table.
fn blocks<'a>(declares: &'a DeTable<'a>, kind: &str) -> impl Iterator<Item = &'a DeTable<'a>> {
    let written = match key(declares, kind) {
        Some(DeValue::Array(blocks)) => Some(blocks),
        _ => None,
    };
    written
        .into_iter()
        .flat_map(|blocks| blocks.iter())
        .filter_map(|block| match block.get_ref() {
            DeValue::Table(block) => Some(block),
            _ => None,
        })
}

/// A block's id as a refusal names it.
fn id<'a>(block: &'a DeTable<'a>) -> &'a str {
    match key(block, "id") {
        Some(DeValue::String(id)) => id,
        _ => "<no id>",
    }
}

/// The keys of a model block that are not correct.
fn model(block: &DeTable<'_>) -> Option<String> {
    let id = id(block);
    if let Some(DeValue::String(file)) = key(block, "file") {
        return Some(format!(
            "model '{id}' writes file = \"{file}\"; a model names its file as \
             file.path = \"{file}\""
        ));
    }
    if key(block, "animation").is_some() {
        return Some(format!(
            "model '{id}' declares animations; a model block declares none, so declare each in \
             its own [[declares.animation]] block naming the model's file"
        ));
    }
    key(block, "layer").is_some().then(|| {
        format!(
            "model '{id}' writes layer keys, which no longer declare a walk; move the walk to the \
             archetype: state-machines, engine-events and state-animations, with \
             velocity-forward on each [[declares.animation]] block"
        )
    })
}

/// A `bone-map` table of a model or animation block that is not correct.
fn mapping(block: &DeTable<'_>, kind: &str) -> Option<String> {
    let Some(DeValue::Table(old)) = key(block, "bone-map") else {
        return None;
    };
    let id = id(block);
    if key(old, "family").is_some() {
        return Some(format!(
            "{kind} '{id}' writes bone-map.family; write bone-map = \"<id>\", the id of a \
             [[declares.bone-map]] block, or leave it out where a bone map of the rig-spec's own \
             mod fits the file"
        ));
    }
    Some(format!(
        "{kind} '{id}' writes bone-map.bone.<bone>; write bones = [ {{ bone = \"<bone>\", \
         original = \"<its name in the file>\" }} ], one record per bone whose name in the file \
         differs from the rig's"
    ))
}

/// The keys of a `rig-spec` block that are not correct.
fn rig_spec(block: &DeTable<'_>) -> Option<String> {
    let id = id(block);
    if key(block, "reference-model").is_some() {
        return Some(format!(
            "rig-spec '{id}' writes reference-model; a rig-spec names its own file as \
             file.path = \"<path>\""
        ));
    }
    if key(block, "feet").is_some() {
        return Some(format!(
            "rig-spec '{id}' writes feet; write bones-touching-ground, the first written \
             starting each step, or none for a body that does not walk"
        ));
    }
    key(block, "rig-family").is_some().then(|| {
        format!(
            "rig-spec '{id}' writes rig-family.<name>; a bone table is a [[declares.bone-map]] \
             block naming its rig-spec, which any mod may declare"
        )
    })
}

/// The `capsule` of an archetype with the key `length`, which is not correct.
fn capsule_length(block: &DeTable<'_>) -> Option<String> {
    let Some(DeValue::Table(shape)) = key(block, "shape") else {
        return None;
    };
    let capsule = matches!(key(shape, "kind"), Some(DeValue::String(kind)) if kind == "capsule");
    (capsule && key(shape, "length").is_some()).then(|| {
        format!(
            "archetype '{}' writes shape.length on a capsule; a capsule states shape.height, \
             its full height with the caps",
            id(block)
        )
    })
}

/// The pair keys a spring record limited two sides with, each with its two sides in order.
const LIMIT_PAIRS: [(&str, &str, [&str; 2]); 3] = [
    ("limit-back-front", "back-front", ["back", "front"]),
    ("limit-right-left", "right-left", ["right", "left"]),
    ("limit-down-up", "down-up", ["down", "up"]),
];

/// A `springs` record of a model block with a limit pair or with a key that is not correct.
fn spring_record(block: &DeTable<'_>) -> Option<String> {
    let id = id(block);
    let Some(DeValue::Array(records)) = key(block, "springs") else {
        return None;
    };
    records.iter().find_map(|record| {
        let DeValue::Table(record) = record.get_ref() else {
            return None;
        };
        let said = limit_pair(record).or_else(|| renamed_key(record))?;
        let chains: Vec<String> = match key(record, "chains") {
            Some(DeValue::Array(chains)) => {
                chains.iter().map(|bone| written(bone.get_ref())).collect()
            }
            _ => Vec::new(),
        };
        Some(format!(
            "model '{id}': the spring on {} writes {said}",
            chains.join(", ")
        ))
    })
}

/// The keys of a `springs` record that are not correct, each with the key to write.
const RENAMED_SPRING_KEYS: [(&str, &str); 1] = [("gravity-scale", "gravity-factor")];

/// A key of a record that is not correct, with the key to write: `gravity-scale = 0.5; ...`.
fn renamed_key(record: &DeTable<'_>) -> Option<String> {
    RENAMED_SPRING_KEYS.iter().find_map(|(old, now)| {
        let value = written(key(record, old)?);
        Some(format!(
            "{old} = {value}; the key is {now} now: write {now} = {value}"
        ))
    })
}

/// A limit pair of a record, with the limits to write: `limit-back-front = [40.0, 4.0]; ...`.
fn limit_pair(record: &DeTable<'_>) -> Option<String> {
    let one_number = "a limit is one number for each side: write";
    if let Some((name, pair, sides)) = LIMIT_PAIRS
        .iter()
        .find_map(|(name, _, sides)| Some((*name, key(record, name)?, sides)))
    {
        return Some(format!(
            "{name} = {}; {one_number} {}",
            written(pair),
            sides_of(sides, pair)
        ));
    }
    match key(record, "limit")? {
        list @ DeValue::Array(_) => Some(format!(
            "limit = {}; {one_number} limit = <degrees> toward every side, or \
             limit.<side> = <degrees> for back, front, right, left, down or up",
            written(list)
        )),
        DeValue::Table(limit) => {
            if let Some((name, pair, sides)) = LIMIT_PAIRS
                .iter()
                .find_map(|(_, name, sides)| Some((*name, key(limit, name)?, sides)))
            {
                return Some(format!(
                    "limit.{name} = {}; {one_number} {}",
                    written(pair),
                    sides_of(sides, pair)
                ));
            }
            limit.iter().find_map(|(side, value)| {
                matches!(value.get_ref(), DeValue::Array(_)).then(|| {
                    format!(
                        "limit.{side} = {}; {one_number} limit.{side} = <degrees>",
                        written(value.get_ref()),
                        side = side.get_ref()
                    )
                })
            })
        }
        _ => None,
    }
}

/// `limit.back = 40.0, limit.front = 4.0` for a pair of two numbers, placeholders for anything else.
fn sides_of(sides: &[&str; 2], pair: &DeValue<'_>) -> String {
    let [first, second] = sides;
    let numbers = match pair {
        DeValue::Array(items) => match &**items {
            [toward_first, toward_second]
                if is_number(toward_first.get_ref()) && is_number(toward_second.get_ref()) =>
            {
                Some([
                    written(toward_first.get_ref()),
                    written(toward_second.get_ref()),
                ])
            }
            _ => None,
        },
        _ => None,
    };
    match numbers {
        Some([toward_first, toward_second]) => {
            format!("limit.{first} = {toward_first}, limit.{second} = {toward_second}")
        }
        None => format!("limit.{first} = <degrees>, limit.{second} = <degrees>"),
    }
}

fn is_number(value: &DeValue<'_>) -> bool {
    matches!(value, DeValue::Float(_) | DeValue::Integer(_))
}

/// A value as a refusal quotes it, numbers as written: a string bare, a list in brackets.
fn written(value: &DeValue<'_>) -> String {
    match value {
        DeValue::String(text) => text.to_string(),
        DeValue::Integer(number) => number.to_string(),
        DeValue::Float(number) => number.to_string(),
        DeValue::Boolean(truth) => truth.to_string(),
        DeValue::Datetime(time) => time.to_string(),
        DeValue::Array(items) => {
            let items: Vec<String> = items.iter().map(|item| written(item.get_ref())).collect();
            format!("[{}]", items.join(", "))
        }
        DeValue::Table(_) => "{ ... }".to_string(),
    }
}

/// A section of a half that writes its hooks as `hook.<name>` tables or as a `hooks` list.
fn hooks(declares: &DeTable<'_>, half: &str) -> Option<String> {
    let Some(DeValue::Table(section)) = key(declares, half) else {
        return None;
    };
    if key(section, "hook").is_some() {
        return Some(format!(
            "[declares.{half}] writes hook.<name>.default-bindings; a hook of the mod's own is a \
             record in input-hooks: {{ id = \"<name>\", default-bindings = [...] }}, bindings \
             optional"
        ));
    }
    key(section, "hooks").map(|_| {
        format!(
            "[declares.{half}] has a hooks list, which a manifest does not have now; remove the \
             line: ironlark::{half}::hooks!(..) in the code of the half names its hooks"
        )
    })
}

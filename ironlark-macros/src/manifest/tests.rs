use super::{Manifest, read};
use toml::de::{DeTable, DeValue};

/// The fixture `name` under `fixture/`, read.
fn fixture(name: &str) -> Result<Manifest, String> {
    let path = format!("{}/fixture/{name}", env!("CARGO_MANIFEST_DIR"));
    match std::fs::read_to_string(&path) {
        Ok(text) => read(&text),
        Err(cause) => panic!("{path}: {cause}"),
    }
}

fn refusal(name: &str) -> String {
    match fixture(name) {
        Ok(_) => panic!("{name} is refused"),
        Err(refusal) => refusal,
    }
}

/// The first line of each file in `fixture/manifest` is `# accepted`, or `# refused: ` and a part
/// of the message.
#[test]
fn every_shared_fixture_is_read_as_its_first_line_says() {
    let directory = format!("{}/fixture/manifest", env!("CARGO_MANIFEST_DIR"));
    let entries = match std::fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(cause) => panic!("{directory}: {cause}"),
    };
    let mut read_count = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(cause) => panic!("{}: {cause}", path.display()),
        };
        let Some(said) = text.lines().next() else {
            panic!("{} is empty", path.display());
        };
        match (said.strip_prefix("# refused: "), read(&text)) {
            (None, Ok(_)) => assert_eq!(said, "# accepted", "{}", path.display()),
            (None, Err(refusal)) => panic!("{} is refused: {refusal}", path.display()),
            (Some(_), Ok(_)) => panic!("{} is accepted, not refused", path.display()),
            (Some(fragment), Err(refusal)) => assert!(
                refusal.contains(fragment),
                "{}: '{refusal}' does not say '{fragment}'",
                path.display()
            ),
        }
        read_count += 1;
    }
    assert!(read_count > 20, "the fixtures are found");
}

#[test]
fn each_shared_case_gets_the_answer_of_the_engine() {
    let directory = format!("{}/cases", env!("CARGO_MANIFEST_DIR"));
    let entries = match std::fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(cause) => panic!("{directory}: {cause}"),
    };
    let mut read_files = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|extension| extension != "toml") {
            continue;
        }
        read_files += 1;
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(cause) => panic!("{}: {cause}", path.display()),
        };
        let Ok(file) = DeTable::parse(&text) else {
            panic!("{} is TOML", path.display());
        };
        let Some(DeValue::Array(cases)) = super::key(file.get_ref(), "case") else {
            panic!("{} has [[case]] blocks", path.display());
        };
        for case in cases {
            let DeValue::Table(case) = case.get_ref() else {
                panic!("a case is a table");
            };
            let (Some(DeValue::String(answer)), Some(DeValue::String(manifest))) =
                (super::key(case, "answer"), super::key(case, "manifest"))
            else {
                panic!("a case has an answer and a manifest");
            };
            let says = match super::key(case, "says") {
                Some(DeValue::String(says)) => Some(says.as_ref()),
                _ => None,
            };
            match (answer.as_ref(), &read(manifest)) {
                ("accepted", Ok(_)) => {}
                ("refused", Err(why)) => {
                    if let Some(says) = says {
                        assert!(why.contains(says), "'{why}' does not say '{says}'");
                    }
                }
                (answer, Ok(_)) => {
                    panic!("the SDK accepts a manifest that is {answer}:\n{manifest}")
                }
                (answer, Err(why)) => {
                    panic!("the SDK refuses a manifest that is {answer} ({why}):\n{manifest}")
                }
            }
        }
    }
    assert!(read_files > 0, "{directory} holds no case file");
}

#[test]
fn every_block_is_read_by_its_id_in_the_order_written() {
    let read = match fixture("manifest/every-form.toml") {
        Ok(read) => read,
        Err(refusal) => panic!("the fixture reads: {refusal}"),
    };
    assert_eq!(read.sounds, ["engine-hum"]);
    assert_eq!(read.models, ["patrol-boat", "river-boat-2"]);
    assert_eq!(read.animations, ["turret-sweeping"]);
    assert_eq!(read.archetypes, ["patrol-boat", "buoy"]);
    let machines: Vec<(&str, Vec<&str>)> = read
        .state_machines
        .iter()
        .map(|machine| {
            (
                machine.id.as_str(),
                machine.states.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(machines, [("turret", vec!["resting", "sweeping"])]);
    let Some(client) = read.client else {
        panic!("the client half is declared");
    };
    let own: Vec<(&str, &str)> = client
        .input()
        .map(|hook| (hook.name.as_str(), hook.handler.as_str()))
        .collect();
    assert_eq!(
        own,
        [
            ("fire-turret", "fire_turret"),
            ("inspect-hull", "inspect_hull")
        ]
    );
}

#[test]
fn a_block_with_no_id_a_wrong_id_or_no_states_is_refused_naming_the_block() {
    for (name, said) in [
        (
            "animation-without-id.toml",
            "[[declares.animation]] block 2 names no `id`",
        ),
        (
            "animation-id-not-string.toml",
            "[[declares.animation]] block 1 writes an `id` that is not a string",
        ),
        (
            "state-machine-without-states.toml",
            "[[declares.state-machine]] block 1 names no list of `states`; write `states = [",
        ),
    ] {
        let error = refusal(name);
        assert!(error.contains(said), "{name}: {error}");
    }
}

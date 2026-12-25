//! The round trip over `fixture/`: compile a schema the way a mod is built,
//! then read the table, the generated types and the emitted surface back.

use super::declaration::Signal;
use super::options::{Audience, Keep, Order};
use super::{Protocol, items, read_protocol};
use proc_macro2::Span;
use syn::LitStr;

/// The fixture holds the echo mod's shapes: a bus signal, a superseding
/// crossing signal, a plain helper type, and a request answered by the server.
fn read(name: &str) -> syn::Result<Protocol> {
    read_protocol(&LitStr::new(name, Span::call_site()))
}

fn fixture() -> Protocol {
    match read("fixture/protocol.proto") {
        Ok(protocol) => protocol,
        Err(refusal) => panic!("the fixture is read: {refusal}"),
    }
}

fn signal<'a>(protocol: &'a Protocol, name: &str) -> &'a Signal {
    let found = protocol
        .declarations
        .signals
        .iter()
        .find(|signal| signal.name.as_str() == name);
    match found {
        Some(signal) => signal,
        None => panic!("{name} is declared in the fixture"),
    }
}

/// What a mod's own module holds after the line expands.
fn emitted(name: &str) -> String {
    let schema = LitStr::new(name, Span::call_site());
    let tokens = read_protocol(&schema)
        .and_then(|protocol| items::expand(&schema, &protocol.declarations, protocol.payloads));
    match tokens {
        Ok(tokens) => tokens.to_string(),
        Err(refusal) => refusal.to_compile_error().to_string(),
    }
}

/// The types generated for the mod's own schema, which is the first read.
fn own_types(protocol: &Protocol) -> String {
    match protocol.payloads.first() {
        Some(generated) => generated.types.to_string(),
        None => panic!("the mod's own schema generates types"),
    }
}

#[test]
fn an_optioned_message_declares_a_signal_and_carries_its_delivery() {
    let protocol = fixture();

    let declared: Vec<&str> = protocol
        .declarations
        .signals
        .iter()
        .map(|signal| signal.name.as_str())
        .collect();
    assert_eq!(declared, ["pressed", "positions", "value"]);

    let pressed = signal(&protocol, "pressed");
    assert_eq!(pressed.payload.to_string(), "Pressed");
    assert_eq!(pressed.audience, Audience::ServerMods);
    assert_eq!(pressed.transit.keep, Keep::KeepAll);
    assert_eq!(pressed.transit.order, Order::InOrder);

    let positions = signal(&protocol, "positions");
    assert_eq!(positions.payload.to_string(), "Positions");
    assert_eq!(positions.audience, Audience::Clients);
    assert_eq!(positions.transit.keep, Keep::Newest);
    assert_eq!(positions.transit.order, Order::InOrder);

    let value = signal(&protocol, "value");
    assert_eq!(value.payload.to_string(), "Value");
    assert_eq!(value.audience, Audience::Clients);
    assert_eq!(value.transit.keep, Keep::KeepAll);
}

#[test]
fn the_payload_types_are_generated_with_their_tags() {
    let generated = own_types(&fixture());
    for message in [
        "Pressed",
        "Positions",
        "PlayerPos",
        "Value",
        "AdvanceRequest",
    ] {
        assert!(
            generated.contains(&format!("struct {message}")),
            "{message} is generated, in: {generated}"
        );
    }
    assert!(
        generated.contains("tag = \"1\""),
        "a tag comes from the grammar, in: {generated}"
    );
    assert!(
        generated.contains("ironlark :: prost"),
        "the generated code names the prost the SDK re-exports, in: {generated}"
    );
}

#[test]
fn a_platform_field_is_the_sdks_type_with_no_option_around_it() {
    let protocol = match read("fixture/entity.proto") {
        Ok(protocol) => protocol,
        Err(refusal) => panic!("the entity fixture is read: {refusal}"),
    };
    let generated = own_types(&protocol).replace(' ', "");
    for field in [
        "pubone:ironlark::Entity,",
        "pubmaybe:::core::option::Option<ironlark::Entity>,",
        "pubmany:ironlark::prost::alloc::vec::Vec<ironlark::Entity>,",
        "pubnested:ironlark::Entity,",
        "pubwho:ironlark::SessionId,",
    ] {
        assert!(generated.contains(field), "{field} in: {generated}");
    }
    assert!(
        generated.contains("message,required,tag=\"1\""),
        "a plain entity field is always present, in: {generated}"
    );
}

#[test]
fn the_own_schema_emits_each_signal_and_request_with_its_name_audience_and_transit() {
    let said = emitted("fixture/protocol.proto");
    for held in [
        "pub mod signal",
        "pub use super :: ironlark_echo :: Pressed",
        "pub use super :: ironlark_echo :: Positions",
        "pub use super :: ironlark_echo :: Value",
        "pub mod request",
        "pub use super :: ironlark_echo :: AdvanceRequest",
        "impl :: ironlark :: protocol :: SignalSpec for ironlark_echo :: Positions",
        "type Audience = :: ironlark :: protocol :: Clients",
        "type Audience = :: ironlark :: protocol :: ServerMods",
        "const NAME : & 'static str = \"positions\"",
        "keep : :: ironlark :: protocol :: Keep :: Newest",
        "order : :: ironlark :: protocol :: Order :: InOrder",
        "impl :: ironlark :: protocol :: RequestSpec for ironlark_echo :: AdvanceRequest",
        "type Response = ironlark_echo :: Value",
        "const NAME : & 'static str = \"advance\"",
    ] {
        assert!(said.contains(held), "{held} is emitted, in: {said}");
    }
    assert!(
        !said.contains("pub use super :: ironlark_echo :: PlayerPos"),
        "a message with no option is listed under no kind, in: {said}"
    );
}

#[test]
fn a_schema_that_the_sdk_cannot_serve_is_refused_naming_the_cause() {
    for (schema, refusal) in [
        (
            "fixture/wrong-service.proto",
            "service `Echo` names no half",
        ),
        ("fixture/client-service.proto", "is not served"),
        (
            "fixture/signal-and-request.proto",
            "`Ping` is the signal `ping` and the input of the request `poke`",
        ),
    ] {
        let said = emitted(schema);
        assert!(
            said.contains("compile_error !") && said.contains(refusal),
            "{schema}: {said}"
        );
    }
}

#[test]
fn a_borrowed_schema_lists_only_its_signals_under_the_owner_with_qualified_names() {
    let said = emitted("fixture/workshop/ironlark/freeroam/protocol.proto");
    assert!(!said.contains("compile_error !"), "in: {said}");
    for held in [
        "pub mod ironlark_freeroam",
        "pub use ironlark_freeroam :: *",
        "pub use super :: ironlark_freeroam :: Roamed",
        "pub mod ironlark_buttons { # [doc = \"The signal `pressed`, borrowed from `ironlark:buttons`",
        "pub use super :: super :: ironlark_buttons :: Pressed",
        "impl :: ironlark :: protocol :: SignalSpec for ironlark_buttons :: Pressed",
        "const NAME : & 'static str = \"ironlark:buttons/signal/pressed\"",
        "const NAME : & 'static str = \"ironlark:buttons/signal/lit\"",
        "const NAME : & 'static str = \"roamed\"",
        "type Audience = :: ironlark :: protocol :: ServerMods",
        "keep : :: ironlark :: protocol :: Keep :: Newest",
        "super :: ironlark_buttons :: Plain",
        "The types the `ironlark_freeroam` schema describes.\"] pub mod ironlark_freeroam",
        "The types the `ironlark_buttons` schema describes.\"] pub mod ironlark_buttons",
        "pub struct Plain",
    ] {
        assert!(said.contains(held), "{held} is emitted, in: {said}");
    }
    for absent in [
        "pub mod request",
        "pub use super :: super :: ironlark_buttons :: Plain",
    ] {
        assert!(
            !said.contains(absent),
            "{absent} is not emitted, in: {said}"
        );
    }
}

/// A mod may borrow and mint nothing itself. Its own module then generates no
/// source, and it must still be the one the bare re-export reaches: taking the
/// first module that generated something would publish an owner's whole schema
/// under this mod's own name.
#[test]
fn a_borrower_minting_nothing_keeps_its_own_module() {
    let said = emitted("fixture/workshop/ironlark/watchman/protocol.proto");
    assert!(!said.contains("compile_error !"), "in: {said}");
    assert!(
        said.contains("pub mod ironlark_watchman { }")
            && said.contains("pub use ironlark_watchman :: *"),
        "the own module is emitted empty and re-exported, in: {said}"
    );
    assert!(
        !said.contains("pub use ironlark_buttons :: *"),
        "the owner's schema is not this mod's own, in: {said}"
    );
}

/// The name the compile settles on for the mod's own file. It is the identity
/// the shipped descriptor carries, so it has to be the install path and not
/// where the crate happened to be built.
fn compiled_names(relative: &str) -> Vec<String> {
    let directory = match std::env::var("CARGO_MANIFEST_DIR") {
        Ok(directory) => directory,
        Err(_) => panic!("cargo sets the manifest directory"),
    };
    let path = std::path::Path::new(&directory).join(relative);
    let compiler = match super::schema::compile(&path) {
        Ok(compiler) => compiler,
        Err(refusal) => panic!("{relative} compiles: {refusal}"),
    };
    compiler
        .files()
        .map(|file| file.name().to_owned())
        .collect()
}

#[test]
fn a_schema_is_named_by_its_install_path_from_each_written_path() {
    for written in [
        "fixture/workshop/ironlark/freeroam/protocol.proto",
        "fixture/workshop/ironlark/freeroam/../freeroam/protocol.proto",
    ] {
        let names = compiled_names(written);
        for name in [
            "ironlark/freeroam/protocol.proto",
            "ironlark/buttons/protocol.proto",
            super::schema::OPTIONS,
        ] {
            assert!(
                names.iter().any(|held| held == name),
                "{written}: {name} in {names:?}"
            );
        }
    }
}

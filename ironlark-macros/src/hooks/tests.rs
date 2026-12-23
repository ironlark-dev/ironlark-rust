use super::section::section;
use super::{expand_client, expand_server};
use proc_macro2::TokenStream;
use quote::quote;

fn client(names: TokenStream) -> String {
    expand_client(quote!("fixture/mod.toml"; #names)).to_string()
}

#[test]
fn the_input_hooks_get_their_numbers_in_the_sequence_of_their_names() {
    let said = client(quote!(init, use_door, latch));
    let at = |text: &str| said.find(text);
    let sequence = [
        at("0u32 =>"),
        at("start (latch"),
        at("1u32 =>"),
        at("start (use_door"),
    ];
    assert!(sequence.iter().all(Option::is_some), "in: {said}");
    assert!(sequence.is_sorted(), "in: {said}");
}

#[test]
fn an_input_hook_that_the_list_does_not_name_gets_no_code() {
    let said = client(quote!(init, use_door));
    assert!(!said.contains("compile_error"), "in: {said}");
    assert!(said.contains("0u32 => { }"), "in: {said}");
}

#[test]
fn a_name_that_is_not_a_hook_or_a_name_two_times_is_refused_naming_it() {
    for (said, refusal) in [
        (
            expand_server(quote!(init, on_jion)).to_string(),
            "`on_jion` is not a hook of a server half. The hooks are `init`, `on_join`, \
             `on_leave`, `on_tick`, `on_interact`, `on_contact`, `on_control_changed`",
        ),
        (
            client(quote!(init, slam)),
            "`slam` is not a hook of a client half. The hooks are `init`, `on_tick`, and the \
             input hooks of [declares.client] in fixture/mod.toml: `latch`, `use_door`",
        ),
        (
            expand_server(quote!(on_tick, on_tick)).to_string(),
            "`on_tick` is in the list two times",
        ),
    ] {
        assert!(said.contains(refusal), "in: {said}");
    }
}

#[test]
fn the_section_holds_the_hooks_of_the_contract_and_no_input_hook() {
    let said = client(quote!(on_tick, use_door));
    assert!(
        said.contains("[u8 ; 11usize] = [1u8 , 1u8 , 0u8 , 7u8 , 111u8 , 110u8 , 95u8 , 116u8 , 105u8 , 99u8 , 107u8]"),
        "in: {said}"
    );
}

fn section_bytes(names: &[&str]) -> syn::Result<Vec<u8>> {
    let item: syn::ItemStatic = syn::parse2(section(names)?)?;
    let syn::Expr::Array(array) = *item.expr else {
        return Err(syn::Error::new_spanned(
            item.expr,
            "the section is not an array",
        ));
    };
    array
        .elems
        .iter()
        .map(|byte| match byte {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Int(number),
                ..
            }) => number.base10_parse::<u8>(),
            other => Err(syn::Error::new_spanned(other, "not a byte")),
        })
        .collect()
}

#[test]
fn the_section_has_the_form_that_the_engine_reads() -> syn::Result<()> {
    let longest = "n".repeat(255);
    let one = [&[1, 1, 0, 7][..], b"on_tick"].concat();
    let one_longest = [&[1, 1, 0, 255][..], longest.as_bytes()].concat();
    for (names, bytes) in [
        (Vec::new(), vec![1, 0, 0]),
        (vec!["on_tick"], one),
        (vec![longest.as_str()], one_longest),
    ] {
        assert_eq!(section_bytes(&names)?, bytes, "{names:?}");
    }
    Ok(())
}

#[test]
fn a_half_with_no_init_in_the_list_starts_no_function_of_the_author_at_init() {
    let said = expand_server(quote!(on_tick)).to_string();
    assert!(!said.contains("async fn init"), "in: {said}");
    assert!(said.contains("async fn on_tick"), "in: {said}");
}

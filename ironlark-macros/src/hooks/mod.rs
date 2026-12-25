//! `ironlark::server::hooks!` and `ironlark::client::hooks!`: the line that names the hook
//! functions of a half and connects them to the contract.

pub(crate) mod declared;
mod generate;
mod list;
mod realm;
mod section;

use crate::manifest::{MANIFEST, Manifest, read_manifest};
use declared::Half;
use list::List;
use proc_macro2::{Ident, TokenStream};
use realm::{ContractHook, Realm, named};
use syn::LitStr;

pub(crate) enum Named<'a> {
    Contract(&'a Ident, &'static ContractHook),
    Input(&'a Ident),
}

pub fn expand_server(input: TokenStream) -> TokenStream {
    expand(Realm::Server, input)
}

pub fn expand_client(input: TokenStream) -> TokenStream {
    expand(Realm::Client, input)
}

fn expand(realm: Realm, input: TokenStream) -> TokenStream {
    match syn::parse2::<List>(input).and_then(|list| rebuild(realm, &list)) {
        Ok(tokens) => tokens,
        Err(refusal) => refusal.to_compile_error(),
    }
}

fn rebuild(realm: Realm, list: &List) -> syn::Result<TokenStream> {
    let manifest = match (&list.manifest, realm) {
        (Some(path), Realm::Server) => {
            return Err(syn::Error::new(
                path.span(),
                "`ironlark::server::hooks!` takes only the names of the hook functions",
            ));
        }
        (Some(path), Realm::Client) => path.clone(),
        (None, _) => LitStr::new(MANIFEST, proc_macro2::Span::call_site()),
    };
    let read = match realm {
        Realm::Server => None,
        Realm::Client => present(&manifest)?
            .then(|| read_manifest(&manifest))
            .transpose()?,
    };
    let half = read.as_ref().and_then(|read| read.client.as_ref());
    let named = names(realm, list, &manifest, read.as_ref(), half)?;
    generate::generate(realm, &named, half, read.is_some().then_some(&manifest))
}

/// A half with no manifest at that position has no input hooks.
fn present(manifest: &LitStr) -> syn::Result<bool> {
    let directory = std::env::var("CARGO_MANIFEST_DIR").map_err(|_| {
        syn::Error::new(
            manifest.span(),
            "CARGO_MANIFEST_DIR is unset; build with cargo",
        )
    })?;
    Ok(std::path::Path::new(&directory)
        .join(manifest.value())
        .is_file())
}

fn names<'a>(
    realm: Realm,
    list: &'a List,
    manifest: &LitStr,
    read: Option<&Manifest>,
    half: Option<&Half>,
) -> syn::Result<Vec<Named<'a>>> {
    let mut named = Vec::with_capacity(list.names.len());
    for (index, name) in list.names.iter().enumerate() {
        let written = name.to_string();
        if list.names[..index].contains(name) {
            return Err(syn::Error::new(
                name.span(),
                format!("`{written}` is in the list two times; write each hook one time"),
            ));
        }
        if let Some(hook) = realm.hook(&written) {
            named.push(Named::Contract(name, hook));
            continue;
        }
        if half.and_then(|half| half.declares(&written)).is_some() {
            named.push(Named::Input(name));
            continue;
        }
        return Err(syn::Error::new(
            name.span(),
            not_a_hook(realm, &written, manifest, read, half),
        ));
    }
    Ok(named)
}

fn not_a_hook(
    realm: Realm,
    written: &str,
    manifest: &LitStr,
    read: Option<&Manifest>,
    half: Option<&Half>,
) -> String {
    let contract = named(realm.contract().iter().map(|hook| hook.name));
    let section = realm.section();
    let said = format!("`{written}` is not a hook of a {section} half. The hooks are {contract}");
    match (realm, read, half) {
        (Realm::Server, _, _) => said,
        (Realm::Client, None, _) => format!(
            "{said}. The input hooks come from [declares.client] in {}, and that file is not there",
            manifest.value()
        ),
        (Realm::Client, Some(_), None) => format!(
            "{said}. {} has no input hooks: an input hook is a record in input-hooks under \
             [declares.client]: {{ id = \"{}\" }}",
            manifest.value(),
            written.replace('_', "-")
        ),
        (Realm::Client, Some(_), Some(half)) => format!(
            "{said}, and the input hooks of [declares.client] in {}: {}",
            manifest.value(),
            named(half.input().map(|hook| hook.handler.as_str()))
        ),
    }
}

#[cfg(test)]
mod tests;

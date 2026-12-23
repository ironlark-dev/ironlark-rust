//! The code that `hooks!` makes. An `impl` of the trait of the half starts each function of the
//! list. The export makes the half, and a section gives the names of its hooks.

use super::Named;
use super::declared::Half;
use super::realm::{INPUT_HOOK, Input, Realm};
use super::section::section;
use proc_macro2::{Ident, Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::LitStr;

pub(super) fn generate(
    realm: Realm,
    named: &[Named<'_>],
    half: Option<&Half>,
    manifest: Option<&LitStr>,
) -> syn::Result<TokenStream> {
    let methods = named.iter().filter_map(|name| match name {
        Named::Contract(function, hook) => Some(method(function, hook.name, hook.inputs)),
        Named::Input(_) => None,
    });
    let dispatch = half.map(|half| input_dispatch(half, named));
    let contract: Vec<&str> = named
        .iter()
        .filter_map(|name| match name {
            Named::Contract(_, hook) => Some(hook.name),
            Named::Input(_) => None,
        })
        .collect();
    let section = section(&contract)?;
    let tracked = manifest.map(|manifest| {
        quote! {
            const __IRONLARK_CLIENT_HOOKS_TRACKED: &str =
                include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", #manifest));
        }
    });
    let (half_type, contract_trait, export) = match realm {
        Realm::Server => (
            quote!(__IronlarkServerHalf),
            quote!(::ironlark::server::ServerMod),
            quote!(::ironlark::export_server),
        ),
        Realm::Client => (
            quote!(__IronlarkClientHalf),
            quote!(::ironlark::client::ClientMod),
            quote!(::ironlark::export_client),
        ),
    };
    Ok(quote! {
        #[doc(hidden)]
        struct #half_type;

        impl #contract_trait for #half_type {
            #(#methods)*
            #dispatch
        }

        #export!(#half_type);

        #section
        #tracked
    })
}

fn method(function: &Ident, name: &str, inputs: &[Input]) -> TokenStream {
    let method = Ident::new(name, Span::call_site());
    let names: Vec<Ident> = inputs
        .iter()
        .map(|input| Ident::new(input.name, Span::call_site()))
        .collect();
    let kinds = inputs.iter().map(|input| input.kind.tokens());
    let call = start(function, inputs, &names);
    quote! {
        async fn #method(#(#names: #kinds),*) {
            #call
        }
    }
}

/// The call of a hook function. The bound of `HookFunction` gives the error message for a function
/// with incorrect inputs, and the call goes directly to the function.
fn start(function: &Ident, inputs: &[Input], names: &[Ident]) -> TokenStream {
    let kinds = inputs.iter().map(|input| input.kind.tokens());
    quote_spanned! {function.span()=>
        <_ as ::ironlark::HookFunction<(#(#kinds,)*)>>::start(#function, (#(#names,)*)).await
    }
}

/// The `match` that starts the input hook of the number that the engine gives. An input hook that
/// the list does not name gets no code, and the engine gives it no edge.
fn input_dispatch(half: &Half, named: &[Named<'_>]) -> TokenStream {
    let names: Vec<Ident> = INPUT_HOOK
        .iter()
        .map(|input| Ident::new(input.name, Span::call_site()))
        .collect();
    let arms: Vec<TokenStream> = half
        .input()
        .enumerate()
        .map(|(position, hook)| {
            let number = u32::try_from(position).unwrap_or(u32::MAX);
            let function = named.iter().find_map(|name| match name {
                Named::Input(function) if *function == hook.handler.as_str() => Some(*function),
                _ => None,
            });
            match function {
                Some(function) => {
                    let call = start(function, INPUT_HOOK, &names);
                    quote! { #number => #call, }
                }
                None => quote! { #number => {} },
            }
        })
        .collect();
    if arms.is_empty() {
        return TokenStream::new();
    }
    quote! {
        async fn on_input(ctx: ::ironlark::Context, hook: u32, edge: ::ironlark::client::InputEdge) {
            match hook {
                #(#arms)*
                unrouted => ::ironlark::protocol::unrouted_hook(unrouted),
            }
        }
    }
}

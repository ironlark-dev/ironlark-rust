use proc_macro2::{Ident, TokenStream};
use quote::quote;

/// One field as the write of its component sets it.
pub(super) struct WrittenField<'a> {
    pub(super) member: &'a Ident,
    pub(super) id: &'a str,
    pub(super) value_type: &'a TokenStream,
    pub(super) docs: &'a [String],
}

/// The type `Write` of one component: one method for each field, and one host operation at
/// `.await` for all fields that the methods set.
pub(super) fn write_type(
    component: &str,
    fields: &[WrittenField<'_>],
    example: &TokenStream,
) -> TokenStream {
    let count = fields.len();
    let methods = fields.iter().enumerate().map(|(slot, field)| {
        let WrittenField {
            member,
            id,
            value_type,
            docs,
        } = field;
        let first = format!("Sets the field `{id}` in this write.");
        let more = (!docs.is_empty()).then(|| quote! { #[doc = ""] #(#[doc = #docs])* });
        quote! {
            #[doc = #first]
            #more
            pub fn #member(mut self, value: #value_type) -> Self {
                self.values[#slot] = ::core::option::Option::Some(
                    <#value_type as ::ironlark::FieldType>::into_value(value),
                );
                self
            }
        }
    });
    let doc = format!(
        "A write of the fields of the component `{component}` on one entity. \
         `Entity::set_component` gives it. Each method sets one field. The `.await` writes the \
         fields that the methods set, in one host operation. A field that two methods set gets \
         the second value."
    );
    quote! {
        #[doc = #doc]
        #example
        #[must_use = "a write changes nothing until its `.await`"]
        pub struct Write<Op> {
            pub(crate) entity: ::ironlark::Entity,
            pub(crate) values: [::core::option::Option<::ironlark::server::Value>; #count],
            pub(crate) operation: Op,
        }

        impl<Op> Write<Op> {
            #(#methods)*
        }

        impl<Op: ::ironlark::HostOperation<::ironlark::protocol::WriteInput<Fields>>>
            ::core::future::IntoFuture for Write<Op>
        {
            type Output = Op::Output;
            type IntoFuture = Op::Future;

            fn into_future(self) -> Op::Future {
                self.operation.start(::ironlark::protocol::WriteInput {
                    entity: self.entity,
                    values: self.values,
                })
            }
        }
    }
}

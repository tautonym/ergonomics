//! Contextual closure typing and lazy errors without converting the error value.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{DeriveInput, Expr, Field, Member};

use super::fresh_binding;

pub(super) fn expand(
    owner: &DeriveInput,
    field: &Field,
    member: &Member,
    condition: &Expr,
    error: &Expr,
) -> TokenStream {
    let accepted = fresh_binding(owner, "__ergonomics_validation_accepted");
    let call = if matches!(condition, Expr::Closure(_)) {
        let helper = fresh_binding(owner, "__ergonomics_validation_predicate");
        let value_type = fresh_binding(owner, "__ErgonomicsValidationValue");
        let predicate_type = fresh_binding(owner, "__ErgonomicsValidationPredicate");
        let value = fresh_binding(owner, "__ergonomics_validation_value");
        let predicate = fresh_binding(owner, "__ergonomics_validation_rule");
        let field_type = &field.ty;
        quote! {
            {
                fn #helper<#value_type: ?::core::marker::Sized, #predicate_type>(
                    #value: &#value_type,
                    #predicate: #predicate_type,
                ) -> ::core::primitive::bool
                where
                    #predicate_type: ::core::ops::FnOnce(&#value_type) -> ::core::primitive::bool,
                {
                    #predicate(#value)
                }
                #helper::<#field_type, _>(&self.#member, #condition)
            }
        }
    } else {
        quote_spanned!(condition.span()=> (#condition)(&self.#member))
    };
    quote! {
        {
            let #accepted: ::core::primitive::bool = #call;
            if !#accepted {
                return ::core::result::Result::Err(#error);
            }
        }
    }
}

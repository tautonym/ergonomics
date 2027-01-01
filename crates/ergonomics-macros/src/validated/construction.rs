//! Emit the single checked construction path in its owner's original scope.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;

use super::normalize::arguments;
use super::Model;

pub(super) fn expand(model: &Model) -> TokenStream {
    let name = &model.input.ident;
    let visibility = &model.input.vis;
    let (impl_generics, _, where_clause) = model.input.generics.split_for_impl();
    let target = &model.target;
    let field = &model.field.ty;
    let error = &model.options.error;
    let rejection = &model.rejection;
    let arguments = arguments(&model.input.generics);
    let value = &model.value;
    let failure = &model.failure;
    let (input, conversion) = if model.options.into {
        (
            quote!(impl ::core::convert::Into<#field>),
            quote!(let #value: #field = ::core::convert::Into::into(#value);),
        )
    } else {
        (quote!(#field), TokenStream::new())
    };
    let normalizers = model.options.normalize.iter().map(|function| {
        let call = quote_spanned!(function.span()=> (#function)(#value));
        quote!(let #value: #field = #call;)
    });
    let validators = model.options.validate.iter().map(|function| {
        let call = quote_spanned!(function.span()=> (#function)(&#value));
        quote! {
            match #call {
                ::core::result::Result::Ok(()) => {},
                ::core::result::Result::Err(#failure) => {
                    return ::core::result::Result::Err(#rejection {
                        value: #value,
                        error: #failure,
                    });
                }
            }
        }
    });
    let constructed = match &model.field.ident {
        Some(member) => quote!(Self { #member: #value }),
        None => quote!(Self(#value)),
    };
    let documentation = format!(
        "Construct `{name}` after its declared normalization and validation functions.\n\nNormalization runs in list order before validation. The first validation error returns the normalized candidate and the exact error. No original-input rollback, cloning, or panic recovery is inserted."
    );
    quote! {
        impl #impl_generics #target #where_clause {
            #[doc = #documentation]
            #visibility fn new(#value: #input)
                -> ::core::result::Result<Self, #rejection<#(#arguments,)* #error>>
            where
                Self: ::core::marker::Sized,
                #field: ::core::marker::Sized,
                #error: ::core::marker::Sized,
            {
                #conversion
                #(#normalizers)*
                #(#validators)*
                ::core::result::Result::Ok(#constructed)
            }
        }
    }
}

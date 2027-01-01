//! Preserve the normalized candidate without requiring its formatting traits.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Generics;

use super::normalize::arguments;
use super::Model;

pub(super) fn expand(model: &Model) -> TokenStream {
    let visibility = &model.input.vis;
    let name = &model.rejection;
    let error = &model.error_parameter;
    let field = &model.rejection_field;
    let generics = &model.rejection_generics;
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let arguments = arguments(generics);
    let formatting = formatting(generics, model);
    let owner = &model.input.ident;
    let documentation = format!(
        "Rejected construction of `{owner}`.\n\nOwns the candidate after normalization and the first validation error. Recover both with into_parts. The candidate may differ from the original input."
    );
    quote! {
        #[doc = #documentation]
        #visibility struct #name #generics #where_clause {
            value: #field,
            error: #error,
        }

        impl #impl_generics #name<#(#arguments),*> #where_clause {
            /// Borrow the candidate after all selected normalizers completed.
            #visibility fn value(&self) -> &#field {
                &self.value
            }

            /// Borrow the exact first validation error.
            #visibility fn error(&self) -> &#error {
                &self.error
            }

            /// Recover the normalized candidate and its validation error.
            #visibility fn into_parts(self) -> (#field, #error) {
                (self.value, self.error)
            }
        }

        #formatting
    }
}

fn formatting(generics: &Generics, model: &Model) -> TokenStream {
    let name = &model.rejection;
    let error = &model.error_parameter;
    let mut debug = generics.clone();
    debug
        .make_where_clause()
        .predicates
        .push(syn::parse_quote!(#error: ::core::fmt::Debug));
    let (debug_impl, _, debug_where) = debug.split_for_impl();
    let mut display = generics.clone();
    display
        .make_where_clause()
        .predicates
        .push(syn::parse_quote!(#error: ::core::fmt::Display));
    let (display_impl, _, display_where) = display.split_for_impl();
    let mut source = generics.clone();
    source
        .make_where_clause()
        .predicates
        .push(syn::parse_quote!(#error: ::core::error::Error + 'static));
    let (source_impl, _, source_where) = source.split_for_impl();
    let arguments = arguments(generics);
    let formatter = &model.formatter;
    let label = name.to_string();
    quote! {
        impl #debug_impl ::core::fmt::Debug for #name<#(#arguments),*> #debug_where {
            fn fmt(&self, #formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #formatter.debug_struct(#label).field("error", &self.error).finish_non_exhaustive()
            }
        }

        impl #display_impl ::core::fmt::Display for #name<#(#arguments),*> #display_where {
            fn fmt(&self, #formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                <#error as ::core::fmt::Display>::fmt(&self.error, #formatter)
            }
        }

        impl #source_impl ::core::error::Error for #name<#(#arguments),*> #source_where {
            fn source(&self) -> ::core::option::Option<&(dyn ::core::error::Error + 'static)> {
                ::core::option::Option::Some(&self.error)
            }
        }
    }
}

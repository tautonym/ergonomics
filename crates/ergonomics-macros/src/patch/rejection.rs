//! Recoverable owned rejection with error-only formatting requirements.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{parse_quote, GenericParam, Generics};

use super::Model;

pub(super) fn specialized_type(model: &Model) -> TokenStream {
    let name = &model.error_name;
    let error = model.options.error.as_ref().expect("checked Patch error");
    let arguments = arguments(&model.input.generics);
    quote!(#name<#(#arguments,)* #error>)
}

pub(super) fn expand(model: &Model) -> syn::Result<TokenStream> {
    if model.options.validate.is_none() {
        return Ok(TokenStream::new());
    }
    let visibility = &model.input.vis;
    let name = &model.error_name;
    let patch = &model.name;
    let target = &model.target;
    let error = &model.error_parameter;
    let (_, patch_arguments, _) = model.generics.split_for_impl();
    let mut generics = model.generics.clone();
    for parameter in &mut generics.params {
        match parameter {
            GenericParam::Type(parameter) => {
                parameter.eq_token = None;
                parameter.default = None;
            }
            GenericParam::Const(parameter) => {
                parameter.eq_token = None;
                parameter.default = None;
            }
            GenericParam::Lifetime(_) => {}
        }
    }
    generics.params.push(parse_quote!(#error));
    generics
        .make_where_clause()
        .predicates
        .push(parse_quote!(#target: ::core::marker::Sized));
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let formatting = formatting(&generics, model);
    let documentation = format!(
        "A rejected `{patch}` application.\n\nOwns the original value, its reusable staged patch, and the validator error. Recover them with into_parts."
    );
    Ok(quote! {
        #[doc = #documentation]
        #visibility struct #name #generics #where_clause {
            original: #target,
            patch: #patch #patch_arguments,
            error: #error,
        }

        impl #impl_generics #name #type_generics #where_clause {
            /// Borrow the original owner after its selected bindings were restored.
            #visibility fn original(&self) -> &#target {
                &self.original
            }

            /// Borrow the original staged patch after rejection.
            #visibility fn patch(&self) -> &#patch #patch_arguments {
                &self.patch
            }

            /// Borrow the validator's error.
            #visibility fn error(&self) -> &#error {
                &self.error
            }

            /// Recover the original owner, reusable patch, and validator error.
            #visibility fn into_parts(self) -> (#target, #patch #patch_arguments, #error) {
                (self.original, self.patch, self.error)
            }
        }

        #formatting
    })
}

fn formatting(generics: &Generics, model: &Model) -> TokenStream {
    let name = &model.error_name;
    let error = &model.error_parameter;
    let mut debug = generics.clone();
    debug
        .make_where_clause()
        .predicates
        .push(parse_quote!(#error: ::core::fmt::Debug));
    let (debug_impl, debug_args, debug_where) = debug.split_for_impl();
    let mut display = generics.clone();
    display
        .make_where_clause()
        .predicates
        .push(parse_quote!(#error: ::core::fmt::Display));
    let (display_impl, display_args, display_where) = display.split_for_impl();
    let mut source = generics.clone();
    source
        .make_where_clause()
        .predicates
        .push(parse_quote!(#error: ::core::error::Error + 'static));
    let (source_impl, source_args, source_where) = source.split_for_impl();
    let formatter = &model.binding;
    let label = name.to_string();
    quote! {
        impl #debug_impl ::core::fmt::Debug for #name #debug_args #debug_where {
            fn fmt(&self, #formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #formatter.debug_struct(#label).field("error", &self.error).finish_non_exhaustive()
            }
        }

        impl #display_impl ::core::fmt::Display for #name #display_args #display_where {
            fn fmt(&self, #formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                <#error as ::core::fmt::Display>::fmt(&self.error, #formatter)
            }
        }

        impl #source_impl ::core::error::Error for #name #source_args #source_where {
            fn source(&self) -> ::core::option::Option<&(dyn ::core::error::Error + 'static)> {
                ::core::option::Option::Some(&self.error)
            }
        }
    }
}

fn arguments(generics: &Generics) -> Vec<TokenStream> {
    generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Lifetime(parameter) => {
                let name = &parameter.lifetime;
                quote!(#name)
            }
            GenericParam::Type(parameter) => {
                let name = &parameter.ident;
                quote!(#name)
            }
            GenericParam::Const(parameter) => {
                let name = &parameter.ident;
                quote!({ #name })
            }
        })
        .collect()
}

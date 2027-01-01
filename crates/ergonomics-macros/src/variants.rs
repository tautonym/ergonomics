//! Selected enum inspection, borrowed payloads, and lossless owned extraction.

use std::collections::{HashMap, HashSet};

use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::{Attribute, Data, DeriveInput, Error, Fields, GenericParam, Meta, Token, Variant};

#[derive(Default)]
struct Options {
    predicate: Option<Span>,
    borrowed: Option<Span>,
    owned: Option<Span>,
    name: Option<Ident>,
}

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    if let Some(attribute) = input
        .attrs
        .iter()
        .find(|attribute| attribute.path().is_ident("variant"))
    {
        return Err(Error::new_spanned(
            attribute,
            "put #[variant(...)] on enum variants, not on the enum itself",
        ));
    }
    let Data::Enum(data) = &input.data else {
        return Err(Error::new_spanned(&input.ident, "Variants supports enums"));
    };

    let mut methods = Vec::new();
    let mut method_names = HashMap::<String, Span>::new();
    let mut stems = HashMap::<String, Span>::new();
    let mut used_bindings = declared_names(&input);
    let mut errors = None;
    let visibility = &input.vis;
    // An exhaustive single-variant match needs no fallback. Omitting it avoids
    // unreachable-pattern warnings without broadly suppressing user lints.
    let needs_fallback = data.variants.len() > 1;

    for variant in &data.variants {
        // Helper attributes on fields never select an operation. Diagnose them
        // even when the containing variant was not selected, rather than
        // silently accepting an annotation that has no effect.
        for field in &variant.fields {
            for attribute in &field.attrs {
                if attribute.path().is_ident("variant") {
                    combine_error(
                        &mut errors,
                        Error::new_spanned(
                            attribute,
                            "put #[variant(...)] on enum variants, not on payload fields",
                        ),
                    );
                }
            }
        }
        let options = match variant_options(variant) {
            Ok(Some(options)) => options,
            Ok(None) => continue,
            Err(error) => {
                combine_error(&mut errors, error);
                continue;
            }
        };
        if let Err(error) = reject_conditional(variant) {
            combine_error(&mut errors, error);
            continue;
        }

        let variant_name = &variant.ident;
        let stem = options
            .name
            .as_ref()
            .map(|name| name.unraw().to_string())
            .unwrap_or_else(|| snake_case(&variant_name.unraw().to_string()));
        let method_span = options
            .name
            .as_ref()
            .map_or_else(|| variant_name.span(), Ident::span);
        if let Err(error) = register_stem(&mut stems, &stem, method_span) {
            combine_error(&mut errors, error);
            continue;
        }
        let docs = variant
            .attrs
            .iter()
            .filter(|attribute| attribute.path().is_ident("doc"))
            .collect::<Vec<_>>();

        if options.predicate.is_some() {
            let method = format_ident!("is_{stem}", span = method_span);
            if let Err(error) = register_method(&mut method_names, &method) {
                combine_error(&mut errors, error);
            } else {
                let pattern = ignore_pattern(variant);
                let fallback = needs_fallback.then(|| quote!(_ => false,));
                let documentation = format!(
                    "Returns whether this value is the `{}` variant without moving its payload.",
                    variant_name.unraw(),
                );
                methods.push(quote! {
                    #(#docs)*
                    #[doc = #documentation]
                    #[must_use = "this method returns whether the variant matches"]
                    #[allow(non_snake_case)]
                    #visibility fn #method(&self) -> bool {
                        match self {
                            #pattern => true,
                            #fallback
                        }
                    }
                });
            }
        }

        if options.borrowed.is_some() || options.owned.is_some() {
            let bindings = variant
                .fields
                .iter()
                .enumerate()
                .map(|(index, _)| {
                    fresh_binding(
                        &format!("__ergonomics_variant_field{index}"),
                        &mut used_bindings,
                    )
                })
                .collect::<Vec<_>>();
            let pattern = payload_pattern(variant, &bindings);
            let value = payload_shape(bindings.iter().map(|binding| quote!(#binding)));

            if options.borrowed.is_some() {
                let method = format_ident!("as_{stem}", span = method_span);
                if let Err(error) = register_method(&mut method_names, &method) {
                    combine_error(&mut errors, error);
                } else {
                    let output = payload_shape(variant.fields.iter().map(|field| {
                        let ty = &field.ty;
                        quote!(&#ty)
                    }));
                    let fallback =
                        needs_fallback.then(|| quote!(_ => ::core::option::Option::None,));
                    let documentation = format!(
                        "Borrows the `{}` payload when the variant matches.\n\nZero fields produce (), one field produces a reference to that field, and multiple fields produce references in declaration order. A mismatch returns None without modifying the enum.",
                        variant_name.unraw(),
                    );
                    methods.push(quote! {
                        #(#docs)*
                        #[doc = #documentation]
                        #[must_use = "this method returns an optional borrowed variant payload"]
                        #[allow(non_snake_case)]
                        #visibility fn #method(&self) -> ::core::option::Option<#output> {
                            // Borrowed match ergonomics supplies the references;
                            // explicit ref bindings would be invalid in some
                            // Rust 2024 patterns with an inherited ref mode.
                            match self {
                                #pattern => ::core::option::Option::Some(#value),
                                #fallback
                            }
                        }
                    });
                }
            }

            if options.owned.is_some() {
                let method = format_ident!("try_into_{stem}", span = method_span);
                if let Err(error) = register_method(&mut method_names, &method) {
                    combine_error(&mut errors, error);
                } else {
                    let output = payload_shape(variant.fields.iter().map(|field| {
                        let ty = &field.ty;
                        quote!(#ty)
                    }));
                    let original =
                        fresh_binding("__ergonomics_variant_original", &mut used_bindings);
                    let fallback = needs_fallback
                        .then(|| quote!(#original => ::core::result::Result::Err(#original),));
                    let documentation = format!(
                        "Consumes this value and extracts the `{}` payload, or returns the original enum in Err.\n\nZero fields produce (), one field produces its value, and multiple fields produce values in declaration order. No clone, allocation, replacement, or destructor bypass is inserted. Ordinary Rust restrictions on moving fields from a Drop owner still apply.",
                        variant_name.unraw(),
                    );
                    methods.push(quote! {
                        #(#docs)*
                        #[doc = #documentation]
                        #[must_use = "handle the payload or recover the original enum from Err"]
                        #[allow(non_snake_case)]
                        // Err(Self) deliberately keeps the original value.
                        // Boxing it would introduce an allocation and change
                        // the public ownership contract for large enums.
                        #[allow(clippy::result_large_err)]
                        #visibility fn #method(self) -> ::core::result::Result<#output, Self> {
                            match self {
                                #pattern => ::core::result::Result::Ok(#value),
                                #fallback
                            }
                        }
                    });
                }
            }
        }
    }

    if let Some(error) = errors {
        return Err(error);
    }
    if methods.is_empty() {
        return Ok(TokenStream::new());
    }
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #name #type_generics #where_clause {
            #(#methods)*
        }
    })
}

fn combine_error(errors: &mut Option<Error>, error: Error) {
    match errors {
        Some(errors) => errors.combine(error),
        None => *errors = Some(error),
    }
}

mod options;
use options::*;

mod patterns;
use patterns::*;

#[cfg(test)]
#[path = "variants_tests.rs"]
mod tests;

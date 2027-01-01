//! Selected, consuming field replacement for ordinary named-field structs.

use std::collections::{HashMap, HashSet};

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::{
    Attribute, Data, DeriveInput, Error, ExprPath, Field, Fields, GenericArgument, GenericParam,
    Ident, Meta, PathArguments, Token, Type,
};

#[derive(Default)]
struct Options {
    name: Option<Ident>,
    into: Option<Span>,
    some: Option<Span>,
    const_fn: Option<Span>,
    validate: Option<ExprPath>,
    validate_with_owner: Option<ExprPath>,
    error: Option<Type>,
}

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    for attribute in &input.attrs {
        if attribute.path().is_ident("with") {
            return Err(Error::new_spanned(
                attribute,
                "put #[with] on each field that should receive a replacement method",
            ));
        }
    }

    reject_packed(&input.attrs)?;
    reject_generic_helpers(&input)?;

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return Err(Error::new_spanned(
                    &input.ident,
                    "With supports structs with named fields",
                ));
            }
        },
        _ => {
            return Err(Error::new_spanned(
                &input.ident,
                "With supports structs with named fields",
            ));
        }
    };

    let value_name = value_parameter_name(&input);
    let mut methods = Vec::new();
    let mut method_names = HashMap::<String, Span>::new();
    let mut errors: Option<Error> = None;

    for field in fields {
        let options = match field_options(field) {
            Ok(Some(options)) => options,
            Ok(None) => continue,
            Err(error) => {
                combine_error(&mut errors, error);
                continue;
            }
        };

        // A derive cannot safely reconstruct an arbitrary cfg_attr predicate.
        // Usually rustc has already removed inactive fields before expansion.
        // When a conditional attribute reaches this parser, reject it rather
        // than emitting a method whose body may refer to an absent field.
        if let Some(attribute) = field
            .attrs
            .iter()
            .find(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
        {
            combine_error(
                &mut errors,
                Error::new_spanned(
                    attribute,
                    "With does not yet support conditional attributes on selected fields",
                ),
            );
            continue;
        }

        let field_name = field.ident.as_ref().expect("named field");
        let method_name = options.name.clone().unwrap_or_else(|| {
            format_ident!("with_{}", field_name.unraw(), span = field_name.span())
        });
        let method_key = method_name.unraw().to_string();
        if let Some(first_span) = method_names.get(&method_key) {
            let mut error = Error::new(
                method_name.span(),
                format!("With would generate `{method_key}` more than once"),
            );
            error.combine(Error::new(
                *first_span,
                "the first generated method is here",
            ));
            combine_error(&mut errors, error);
            continue;
        }
        method_names.insert(method_key, method_name.span());

        let value_type = if let Some(span) = options.some {
            match option_inner(&field.ty) {
                Some(inner) => inner,
                None => {
                    combine_error(
                        &mut errors,
                        Error::new(
                            span,
                            "`some` requires Option<T>, core::option::Option<T>, or std::option::Option<T>; type aliases are not resolved",
                        ),
                    );
                    continue;
                }
            }
        } else {
            &field.ty
        };

        if options.validate.is_some() || options.validate_with_owner.is_some() {
            methods.push(checked::method(
                &input,
                field,
                &method_name,
                value_type,
                &options,
            ));
            continue;
        }

        let parameter_type = if options.into.is_some() {
            quote!(impl ::core::convert::Into<#value_type>)
        } else {
            quote!(#value_type)
        };
        let conversion = options.into.map(|_| {
            quote! {
                let #value_name: #value_type = ::core::convert::Into::into(#value_name);
            }
        });
        let replacement = if options.some.is_some() {
            quote!(::core::option::Option::Some(#value_name))
        } else {
            quote!(#value_name)
        };
        let const_token = options.const_fn.map(|_| quote!(const));
        let visibility = &input.vis;
        let field_docs = field
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("doc"));
        let generated_doc = format!(
            "Returns this value with `{}` replaced.\n\nConsumes `self` and replaces the field using ordinary Rust assignment. No validator is called automatically.",
            field_name.unraw(),
        );

        methods.push(quote! {
            #(#field_docs)*
            #[doc = #generated_doc]
            #[must_use = "this method returns the updated value"]
            #visibility #const_token fn #method_name(mut self, #value_name: #parameter_type) -> Self {
                #conversion
                self.#field_name = #replacement;
                self
            }
        });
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

fn value_parameter_name(input: &DeriveInput) -> Ident {
    let generic_names: HashSet<_> = input
        .generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Type(parameter) => parameter.ident.unraw().to_string(),
            GenericParam::Const(parameter) => parameter.ident.unraw().to_string(),
            GenericParam::Lifetime(parameter) => parameter.lifetime.ident.unraw().to_string(),
        })
        .collect();
    let mut index = 0usize;
    let mut candidate = "value".to_owned();
    while generic_names.contains(&candidate) {
        candidate = format!("value_{index}");
        index += 1;
    }
    Ident::new(&candidate, Span::mixed_site())
}

fn combine_error(errors: &mut Option<Error>, error: Error) {
    match errors {
        Some(errors) => errors.combine(error),
        None => *errors = Some(error),
    }
}

mod checked;
mod options;
use options::*;

#[cfg(test)]
#[path = "with_tests.rs"]
mod tests;

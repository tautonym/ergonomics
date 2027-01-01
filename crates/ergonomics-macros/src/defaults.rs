//! Standard defaults with selected initializers and complete field-type bounds.

use std::collections::HashSet;

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned, ToTokens};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{
    parenthesized, parse_quote, Attribute, Data, DeriveInput, Error, Expr, Field, Fields,
    GenericParam, Generics, Meta, Token, WherePredicate,
};

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    validate_shape(&input)?;
    let options = container_options(&input)?;
    if let Some(span) = options.builder {
        if !matches!(&input.data, Data::Struct(data) if matches!(data.fields, Fields::Named(_))) {
            return Err(Error::new(
                span,
                "#[default(builder)] supports named-field structs only",
            ));
        }
    }
    let (path, fields) = selected_fields(&input)?;
    let mut initializers = fields
        .iter()
        .map(field_initializer)
        .collect::<syn::Result<Vec<_>>>()?;
    if options.builder.is_some() {
        shared::apply(&input, fields, &mut initializers)?;
    }

    let predicates = options.bounds.unwrap_or_else(|| {
        fields
            .iter()
            .zip(&initializers)
            .filter_map(|(field, initializer)| {
                if initializer.is_some() {
                    None
                } else {
                    let ty = &field.ty;
                    // The predicate is generated policy. Keep its trait-bound
                    // tokens at the expansion site, while the interpolated
                    // field type retains its source location. In particular,
                    // an inferred Default requirement conditionally narrows a
                    // ?Sized owner; it does not make that original declaration
                    // needlessly ?Sized for every other use.
                    Some(parse_quote!(#ty: ::core::default::Default))
                }
            })
            .collect()
    });
    let intrinsic = std::iter::once(parse_quote!(Self: ::core::marker::Sized)).chain(
        fields.iter().map(|field| {
            let ty = &field.ty;
            parse_quote!(#ty: ::core::marker::Sized)
        }),
    );
    let generics = with_predicates(&with_predicates(&input.generics, predicates), intrinsic);
    let values = fields
        .iter()
        .zip(&initializers)
        .map(|(field, initializer)| {
            if let Some(expression) = initializer {
                // This is the real owner's Default method, so Self and authored
                // expression macros retain their ordinary scope. No closure,
                // rewrite, cached value, or cross-field binding is introduced.
                quote!(#expression)
            } else {
                let ty = &field.ty;
                quote_spanned!(ty.span()=> <#ty as ::core::default::Default>::default())
            }
        });
    let body = construct(path, fields, values);
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    // Do not mark this automatically_derived: Rust ignores some uses in such
    // impls for dead-code analysis. Authored initializers and bound overrides
    // can be the only real uses of private functions, methods, or traits.
    // Keeping them visible also preserves ordinary diagnostics for user code.
    Ok(quote! {
        impl #impl_generics ::core::default::Default for #name #type_generics #where_clause {
            fn default() -> Self {
                #body
            }
        }
    })
}

fn construct(
    path: TokenStream,
    fields: &Fields,
    values: impl IntoIterator<Item = TokenStream>,
) -> TokenStream {
    let values = values.into_iter();
    match fields {
        Fields::Named(fields) => {
            let names = fields.named.iter().map(|field| &field.ident);
            quote!(#path { #(#names: #values,)* })
        }
        Fields::Unnamed(_) => quote!(#path(#(#values,)*)),
        Fields::Unit => path,
    }
}

fn with_predicates(
    generics: &Generics,
    predicates: impl IntoIterator<Item = WherePredicate>,
) -> Generics {
    let mut generics = generics.clone();
    let mut seen = generics
        .where_clause
        .iter()
        .flat_map(|clause| &clause.predicates)
        .map(|predicate| predicate.to_token_stream().to_string())
        .collect::<HashSet<_>>();
    for predicate in predicates {
        if seen.insert(predicate.to_token_stream().to_string()) {
            generics.make_where_clause().predicates.push(predicate);
        }
    }
    generics
}

mod options;
use options::*;

mod validation;
use validation::*;

mod shared;

#[cfg(test)]
#[path = "defaults_tests.rs"]
mod tests;

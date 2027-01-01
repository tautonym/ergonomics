//! Merge stored-input parameters while retaining the two authored scopes.

use std::collections::HashSet;

use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{parse_quote, Error, ExprPath, GenericParam, Generics, Type};

pub(super) fn check(
    owner: &Generics,
    method: &Generics,
    builder: &Ident,
    target: &Type,
) -> syn::Result<()> {
    if method.params.is_empty() {
        return Ok(());
    }
    let mut seen = HashSet::new();
    for parameter in owner.params.iter().chain(&method.params) {
        let (name, lifetime) = match parameter {
            GenericParam::Lifetime(value) => (value.lifetime.ident.to_string(), true),
            GenericParam::Type(value) => (value.ident.unraw().to_string(), false),
            GenericParam::Const(value) => (value.ident.unraw().to_string(), false),
        };
        if !lifetime && builder.unraw() == name.as_str() {
            return Err(Error::new_spanned(parameter, format!(
                "generic parameter {builder} conflicts with the generated builder type; rename the generic parameter"
            )));
        }
        if !seen.insert((name, lifetime)) {
            return Err(Error::new_spanned(
                parameter,
                "constructor builder generic names must be distinct across the impl and method",
            ));
        }
    }
    for parameter in &method.params {
        let (attributes, defaulted) = match parameter {
            GenericParam::Lifetime(value) => (&value.attrs, false),
            GenericParam::Type(value) => (&value.attrs, value.default.is_some()),
            GenericParam::Const(value) => (&value.attrs, value.default.is_some()),
        };
        super::reject_conditional(attributes)?;
        if defaulted {
            return Err(Error::new_spanned(
                parameter,
                "constructor builders require method generic parameters without defaults",
            ));
        }
    }
    super::generic_names::check(target, owner, method)
}

pub(super) fn merge(owner: &Generics, method: &Generics) -> Generics {
    let mut merged = owner.clone();
    // Preserve the legacy order byte-for-byte when there are no new parameters.
    if !method.params.is_empty() {
        merged.params.clear();
        let parameters = owner.params.iter().chain(&method.params);
        for lifetime in [true, false] {
            merged.params.extend(
                parameters
                    .clone()
                    .filter(|parameter| matches!(parameter, GenericParam::Lifetime(_)) == lifetime)
                    .cloned(),
            );
        }
    }
    if let Some(clause) = &method.where_clause {
        merged
            .make_where_clause()
            .predicates
            .extend(clause.predicates.iter().cloned());
    }
    merged
}

pub(super) fn invocation(target: &Type, method: &Ident, generics: &Generics) -> ExprPath {
    let arguments: Vec<TokenStream> = generics
        .params
        .iter()
        .filter_map(|parameter| {
            match parameter {
                GenericParam::Type(value) => {
                    let name = &value.ident;
                    Some(quote!(#name))
                }
                GenericParam::Const(value) => {
                    let name = &value.ident;
                    Some(quote!({ #name }))
                }
                // Lifetimes may be late-bound; finalized inputs retain their types.
                GenericParam::Lifetime(_) => None,
            }
        })
        .collect();
    if arguments.is_empty() {
        parse_quote!(<#target>::#method)
    } else {
        parse_quote!(<#target>::#method::<#(#arguments),*>)
    }
}

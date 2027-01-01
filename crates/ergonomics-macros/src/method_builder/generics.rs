//! Keep owner parameters on the impl and operation parameters on the entry.

use std::collections::HashSet;

use proc_macro2::{Ident, Span};
use quote::quote;
use syn::ext::IdentExt;
use syn::visit_mut::VisitMut;
use syn::{Error, GenericParam, Generics, Lifetime, Signature, TypePath};

pub(super) fn merge(owner: &Generics, method: &Generics, builder: &Ident) -> syn::Result<Generics> {
    let mut seen = HashSet::new();
    let parameters = owner.params.iter().chain(&method.params);
    for parameter in parameters.clone() {
        let (name, lifetime) = match parameter {
            GenericParam::Lifetime(value) => (value.lifetime.ident.to_string(), true),
            GenericParam::Type(value) => (value.ident.unraw().to_string(), false),
            GenericParam::Const(value) => (value.ident.unraw().to_string(), false),
        };
        if !lifetime && builder.unraw() == name.as_str() {
            return Err(Error::new_spanned(parameter,
                "generic parameter conflicts with the generated method builder type; rename the parameter"));
        }
        if !seen.insert((name, lifetime)) {
            return Err(Error::new_spanned(
                parameter,
                "method builder generic names must be distinct across the impl and method",
            ));
        }
    }
    let mut merged = owner.clone();
    merged.params.clear();
    for lifetime in [true, false] {
        merged.params.extend(
            parameters
                .clone()
                .filter(|parameter| matches!(parameter, GenericParam::Lifetime(_)) == lifetime)
                .cloned(),
        );
    }
    if let Some(clause) = &method.where_clause {
        merged
            .make_where_clause()
            .predicates
            .extend(clause.predicates.iter().cloned());
    }
    Ok(merged)
}

pub(super) fn fresh_lifetime(
    owner: &TypePath,
    generics: &Generics,
    signature: &Signature,
) -> Lifetime {
    #[derive(Default)]
    struct Lifetimes(HashSet<String>);
    impl VisitMut for Lifetimes {
        fn visit_lifetime_mut(&mut self, lifetime: &mut Lifetime) {
            self.0.insert(lifetime.ident.to_string());
        }
    }
    let mut names = Lifetimes::default();
    names.visit_type_path_mut(&mut owner.clone());
    names.visit_generics_mut(&mut generics.clone());
    names.visit_signature_mut(&mut signature.clone());
    let mut name = "__ergonomics_receiver".to_owned();
    while names.0.contains(&name) {
        name.push('_');
    }
    Lifetime::new(&format!("'{name}"), Span::mixed_site())
}

pub(super) fn arguments(generics: &Generics) -> Vec<proc_macro2::TokenStream> {
    generics
        .params
        .iter()
        .filter_map(|parameter| match parameter {
            GenericParam::Type(value) => {
                let name = &value.ident;
                Some(quote!(#name))
            }
            GenericParam::Const(value) => {
                let name = &value.ident;
                Some(quote!({ #name }))
            }
            GenericParam::Lifetime(_) => None,
        })
        .collect()
}

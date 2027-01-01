//! Standard equality and hashing with bounds on actual field types.

use std::collections::HashSet;

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{quote, quote_spanned, ToTokens};
use syn::ext::IdentExt;
use syn::parse::Parse;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{
    parenthesized, parse_quote, Attribute, Data, DeriveInput, Error, Field, Fields, GenericParam,
    Generics, Ident, Member, Meta, Path, Token, WherePredicate,
};

#[derive(Clone, Copy)]
enum EqualityTrait {
    PartialEq,
    Eq,
    Hash,
}

impl EqualityTrait {
    fn name(self) -> &'static str {
        match self {
            Self::PartialEq => "PartialEq",
            Self::Eq => "Eq",
            Self::Hash => "Hash",
        }
    }

    fn helper(self) -> &'static str {
        match self {
            Self::PartialEq => "partial_eq",
            Self::Eq => "eq",
            Self::Hash => "hash",
        }
    }

    fn path(self) -> Path {
        match self {
            Self::PartialEq => parse_quote!(::core::cmp::PartialEq),
            Self::Eq => parse_quote!(::core::cmp::Eq),
            Self::Hash => parse_quote!(::core::hash::Hash),
        }
    }
}

pub(crate) fn expand_partial_eq(input: DeriveInput) -> syn::Result<TokenStream> {
    expand(input, EqualityTrait::PartialEq)
}

pub(crate) fn expand_eq(input: DeriveInput) -> syn::Result<TokenStream> {
    expand(input, EqualityTrait::Eq)
}

pub(crate) fn expand_hash(input: DeriveInput) -> syn::Result<TokenStream> {
    expand(input, EqualityTrait::Hash)
}

fn expand(input: DeriveInput, selected: EqualityTrait) -> syn::Result<TokenStream> {
    validate_shape(&input, selected)?;
    let overrides = bound_override(&input, selected)?;
    let authored_eq_bounds = matches!(selected, EqualityTrait::Eq)
        && overrides
            .as_ref()
            .is_some_and(|predicates| !predicates.is_empty());
    let trait_path = selected.path();
    let predicates = overrides.unwrap_or_else(|| {
        all_fields(&input)
            .into_iter()
            .map(|field| {
                let ty = &field.ty;
                ::syn::parse_quote_spanned!(ty.span()=> #ty: #trait_path)
            })
            .collect()
    });
    let mut generics = with_predicates(&input.generics, predicates);
    if matches!(selected, EqualityTrait::Eq) {
        // An independent PartialEq impl can have stronger requirements than
        // the field types. Eq must retain that intrinsic relationship even
        // when an explicit override replaces inferred field predicates.
        generics = with_predicates(&generics, [parse_quote!(Self: ::core::cmp::PartialEq)]);
    }

    let mut names = Names::new(&input);
    let methods = match selected {
        EqualityTrait::PartialEq => {
            let other = names.fresh("__ergonomics_other");
            let body = partial_eq_body(&input, &other, &mut names);
            quote! {
                fn eq(&self, #other: &Self) -> ::core::primitive::bool {
                    #body
                }
            }
        }
        EqualityTrait::Eq => TokenStream::new(),
        EqualityTrait::Hash => {
            let hasher = names.fresh("__ErgonomicsHasher");
            let state = names.fresh("__ergonomics_hasher");
            let body = hash_body(&input, &state, &mut names);
            quote! {
                fn hash<#hasher: ::core::hash::Hasher>(&self, #state: &mut #hasher) {
                    #body
                }
            }
        }
    };
    let proof = if matches!(selected, EqualityTrait::Eq) {
        eq_field_proof(&input, &generics, &mut names)
    } else {
        TokenStream::new()
    };
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let bound_use = if authored_eq_bounds {
        crate::bound_liveness::expand(name, &generics, names.fresh("__ErgonomicsExplicitBounds"))
    } else {
        TokenStream::new()
    };
    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #trait_path for #name #type_generics #where_clause {
            #methods
        }
        #proof
        #bound_use
    })
}

fn all_fields(input: &DeriveInput) -> Vec<&Field> {
    match &input.data {
        Data::Struct(data) => data.fields.iter().collect(),
        Data::Enum(data) => data
            .variants
            .iter()
            .flat_map(|variant| &variant.fields)
            .collect(),
        Data::Union(data) => data.fields.named.iter().collect(),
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

struct Names {
    used: HashSet<String>,
}

impl Names {
    fn new(input: &DeriveInput) -> Self {
        fn collect(tokens: TokenStream, used: &mut HashSet<String>) {
            for token in tokens {
                match token {
                    TokenTree::Ident(ident) => {
                        used.insert(ident.unraw().to_string());
                    }
                    TokenTree::Group(group) => collect(group.stream(), used),
                    _ => {}
                }
            }
        }
        let mut used = HashSet::new();
        collect(input.to_token_stream(), &mut used);
        Self { used }
    }

    fn fresh(&mut self, prefix: &str) -> Ident {
        let mut index = 0;
        loop {
            let name = format!("{prefix}{index}");
            if self.used.insert(name.clone()) {
                return Ident::new(&name, Span::mixed_site());
            }
            index += 1;
        }
    }
}

mod emission;
use emission::*;

mod validation;
use validation::*;

#[cfg(test)]
#[path = "equality_tests.rs"]
mod tests;

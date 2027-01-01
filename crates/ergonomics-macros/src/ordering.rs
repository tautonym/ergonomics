//! Standard ordering with bounds on complete field types.

use std::collections::HashSet;

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{quote, quote_spanned, ToTokens};
use syn::ext::IdentExt;
use syn::parse::Parse;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit_mut::{self, VisitMut};
use syn::{
    parenthesized, parse_quote, Attribute, Data, DataEnum, DeriveInput, Error, Field, Fields,
    GenericParam, Generics, Ident, Member, Meta, Path, Token, WherePredicate,
};

#[derive(Clone, Copy)]
enum OrderingTrait {
    PartialOrd,
    Ord,
}

impl OrderingTrait {
    fn name(self) -> &'static str {
        match self {
            Self::PartialOrd => "PartialOrd",
            Self::Ord => "Ord",
        }
    }

    fn helper(self) -> &'static str {
        match self {
            Self::PartialOrd => "partial_ord",
            Self::Ord => "ord",
        }
    }

    fn path(self) -> Path {
        match self {
            Self::PartialOrd => parse_quote!(::core::cmp::PartialOrd),
            Self::Ord => parse_quote!(::core::cmp::Ord),
        }
    }

    fn method(self) -> Ident {
        match self {
            Self::PartialOrd => parse_quote!(partial_cmp),
            Self::Ord => parse_quote!(cmp),
        }
    }

    fn output(self) -> TokenStream {
        match self {
            Self::PartialOrd => quote!(::core::option::Option<::core::cmp::Ordering>),
            Self::Ord => quote!(::core::cmp::Ordering),
        }
    }

    fn wrap(self, ordering: TokenStream) -> TokenStream {
        match self {
            Self::PartialOrd => quote!(::core::option::Option::Some(#ordering)),
            Self::Ord => ordering,
        }
    }

    fn intrinsic(self) -> WherePredicate {
        match self {
            Self::PartialOrd => parse_quote!(Self: ::core::cmp::PartialEq),
            Self::Ord => parse_quote!(Self: ::core::cmp::Eq + ::core::cmp::PartialOrd),
        }
    }
}

pub(crate) fn expand_partial_ord(input: DeriveInput) -> syn::Result<TokenStream> {
    expand(input, OrderingTrait::PartialOrd)
}

pub(crate) fn expand_ord(input: DeriveInput) -> syn::Result<TokenStream> {
    expand(input, OrderingTrait::Ord)
}

fn expand(input: DeriveInput, selected: OrderingTrait) -> syn::Result<TokenStream> {
    validate_shape(&input, selected)?;
    let overrides = bound_override(&input, selected)?;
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
    let generics = with_predicates(
        &with_predicates(&input.generics, predicates),
        [selected.intrinsic()],
    );
    let mut names = Names::new(&input);
    let other = names.fresh("__ergonomics_other");
    let body = ordering_body(&input, &other, selected, &mut names)?;
    let method = selected.method();
    let output = selected.output();
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #trait_path for #name #type_generics #where_clause {
            fn #method(&self, #other: &Self) -> #output {
                #body
            }
        }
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

mod comparison;
use comparison::*;

mod discriminants;
use discriminants::*;

mod validation;
use validation::*;

#[cfg(test)]
#[path = "ordering_tests.rs"]
mod tests;

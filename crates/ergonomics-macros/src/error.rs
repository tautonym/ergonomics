//! Error messages, explicit causal chains, and selected owning conversions.

use std::collections::{HashMap, HashSet};

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{format_ident, quote, ToTokens};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit_mut::{self, VisitMut};
use syn::{
    Attribute, Data, DeriveInput, Error, Field, Fields, GenericParam, Generics, Ident, Meta, Type,
    WherePredicate,
};

use crate::formatting;

#[derive(Clone, Copy)]
enum SourceMode {
    Direct,
    Deref,
}

#[derive(Clone, Copy)]
struct Source {
    field: usize,
    mode: SourceMode,
}

struct Case<'a> {
    variant: Option<&'a Ident>,
    fields: &'a Fields,
    transparent: bool,
    source: Option<Source>,
    from: Option<usize>,
}

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    reject_misplaced_helpers(&input.attrs)?;
    for parameter in &input.generics.params {
        let attributes = match parameter {
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
        };
        reject_misplaced_helpers(attributes)?;
    }
    if let Data::Enum(data) = &input.data {
        for variant in &data.variants {
            reject_misplaced_helpers(&variant.attrs)?;
        }
    }

    // The formatting frontend checks all shape/format attributes, including
    // packed layouts and remaining conditional attributes, before either impl
    // is emitted. Error deliberately owns its Display implementation.
    let display = formatting::expand_display(&input, "error")?;
    let cases = match &input.data {
        Data::Struct(data) => vec![parse_case(None, &data.fields, &input.attrs)?],
        Data::Enum(data) => data
            .variants
            .iter()
            .map(|variant| parse_case(Some(&variant.ident), &variant.fields, &variant.attrs))
            .collect::<syn::Result<Vec<_>>>()?,
        Data::Union(_) => unreachable!("formatting rejects unions"),
    };

    let mut from_types = HashMap::<String, Span>::new();
    let mut conversions = Vec::new();
    for case in &cases {
        if let Some(index) = case.from {
            let field = case.fields.iter().nth(index).expect("selected from field");
            let spelling = field.ty.to_token_stream().to_string();
            if let Some(previous) = from_types.insert(spelling, field.ty.span()) {
                let mut error = Error::new_spanned(
                    &field.ty,
                    "duplicate #[from] source type; choose one conversion for this type",
                );
                error.combine(Error::new(previous, "the first conversion source is here"));
                return Err(error);
            }
            conversions.push(expand_from(&input, case, field));
        }
    }
    let error = expand_error(&input, &cases);
    Ok(quote! {
        #display
        #error
        #(#conversions)*
    })
}

struct PredicateSet {
    spellings: HashSet<String>,
}

struct Names {
    used: HashSet<String>,
}

impl Names {
    fn new(input: &DeriveInput) -> Self {
        fn collect(stream: TokenStream, used: &mut HashSet<String>) {
            for token in stream {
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
                return format_ident!("{name}", span = Span::mixed_site());
            }
            index += 1;
        }
    }
}

impl PredicateSet {
    fn new(generics: &Generics) -> Self {
        Self {
            spellings: generics
                .where_clause
                .iter()
                .flat_map(|clause| &clause.predicates)
                .map(|predicate| predicate.to_token_stream().to_string())
                .collect(),
        }
    }

    fn push(&mut self, generics: &mut Generics, predicate: WherePredicate) {
        if self
            .spellings
            .insert(predicate.to_token_stream().to_string())
        {
            generics.make_where_clause().predicates.push(predicate);
        }
    }
}

fn contains_owner(ty: &Type, input: &DeriveInput) -> bool {
    struct OwnerVisitor<'a> {
        name: &'a Ident,
        owner_is_generic: bool,
        found: bool,
    }
    impl VisitMut for OwnerVisitor<'_> {
        fn visit_type_path_mut(&mut self, path: &mut syn::TypePath) {
            // Self in a projection's qualifier is not necessarily the cause
            // type. Keep the exact projected bound instead of dropping it.
            if path.qself.is_some() {
                return;
            }
            if path.path.segments.len() == 1 {
                let segment = &path.path.segments[0];
                if segment.ident == "Self"
                    || (!self.owner_is_generic && segment.ident == *self.name)
                {
                    self.found = true;
                    return;
                }
            }
            visit_mut::visit_type_path_mut(self, path);
        }
    }
    let mut visitor = OwnerVisitor {
        name: &input.ident,
        owner_is_generic: input
            .generics
            .type_params()
            .any(|parameter| parameter.ident == input.ident),
        found: false,
    };
    visitor.visit_type_mut(&mut ty.clone());
    visitor.found
}

mod options;
use options::*;

mod emission;
use emission::*;

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;

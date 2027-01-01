//! Standard Debug with explicit visibility, redaction, omission, and summaries.

use std::collections::HashSet;

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{quote, ToTokens};
use syn::ext::IdentExt;
use syn::{parse_quote, Data, DeriveInput, Field, Generics, Ident, LitStr, WherePredicate};

mod emission;
mod fields;
mod forwarding;
mod layout;
mod liveness;
mod options;
mod shapes;
mod summary;
mod validation;

use fields::{FieldOptions, FieldPolicy};
use options::TypeOptions;
use shapes::Shapes;

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    validation::validate_shape(&input)?;
    let options = TypeOptions::parse(&input)?;
    if options.display {
        return forwarding::expand(&input, options);
    }
    let shapes = Shapes::parse(&input)?;
    let fields = shapes.fields();
    let policies = fields
        .iter()
        .map(|field| FieldOptions::parse(field, options.explicit))
        .collect::<syn::Result<Vec<_>>>()?;
    layout::validate(
        &input,
        &shapes,
        &policies,
        options.non_exhaustive,
        options.named,
    )?;
    let authored_bounds = options
        .bounds
        .as_ref()
        .is_some_and(|bounds| !bounds.is_empty());
    let predicates = options.bounds.unwrap_or_else(|| {
        fields
            .iter()
            .zip(&policies)
            .filter_map(|(field, options)| match &options.policy {
                FieldPolicy::Show => {
                    let ty = &field.ty;
                    Some(parse_quote!(#ty: ::core::fmt::Debug))
                }
                FieldPolicy::Redact(_)
                | FieldPolicy::Skip
                | FieldPolicy::Omit
                | FieldPolicy::Summary(_) => None,
            })
            .collect()
    });
    let generics = with_predicates(&input.generics, predicates);
    let mut names = Names::new(&input);
    let formatter = names.fresh("__ergonomics_debug_formatter");
    let body = emission::body(
        &input,
        &shapes,
        &policies,
        options.non_exhaustive,
        options.named,
        &formatter,
        &mut names,
    );
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let bound_use = if authored_bounds {
        crate::bound_liveness::expand(name, &generics, names.fresh("__ErgonomicsExplicitBounds"))
    } else {
        TokenStream::new()
    };
    let callback_use = liveness::expand(&input, &generics, &fields, &policies, &mut names);
    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics ::core::fmt::Debug for #name #type_generics #where_clause {
            fn fmt(&self, #formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #body
            }
        }
        #bound_use
        #callback_use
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
        Data::Union(_) => unreachable!("validated struct or enum"),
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

fn label(name: &Ident) -> LitStr {
    LitStr::new(&name.unraw().to_string(), name.span())
}

#[cfg(test)]
#[path = "debug_tests.rs"]
mod tests;

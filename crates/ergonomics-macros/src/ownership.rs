//! Standard ownership traits with bounds on actual field types.

use std::collections::HashSet;

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{quote, ToTokens};
use syn::ext::IdentExt;
use syn::parse::Parse;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{
    parenthesized, parse_quote, Attribute, Data, DeriveInput, Error, Field, Fields, GenericParam,
    Generics, Ident, Member, Meta, Path, Token, WherePredicate,
};

#[derive(Clone, Copy)]
enum OwnershipTrait {
    Clone,
    Copy,
}

impl OwnershipTrait {
    fn name(self) -> &'static str {
        match self {
            Self::Clone => "Clone",
            Self::Copy => "Copy",
        }
    }

    fn helper(self) -> &'static str {
        match self {
            Self::Clone => "clone",
            Self::Copy => "copy",
        }
    }

    fn path(self) -> Path {
        match self {
            Self::Clone => parse_quote!(::core::clone::Clone),
            Self::Copy => parse_quote!(::core::marker::Copy),
        }
    }
}

pub(crate) fn expand_clone(input: DeriveInput) -> syn::Result<TokenStream> {
    expand(input, OwnershipTrait::Clone)
}

pub(crate) fn expand_copy(input: DeriveInput) -> syn::Result<TokenStream> {
    expand(input, OwnershipTrait::Copy)
}

fn expand(input: DeriveInput, selected: OwnershipTrait) -> syn::Result<TokenStream> {
    validate_shape(&input, selected)?;
    let overrides = bound_override(&input, selected)?;
    let authored_bounds = overrides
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
    // These are the standard traits' intrinsic requirements, independent of
    // whether inferred field bounds were replaced by an explicit override.
    // Copy stays conditional on the actual Clone impl, which can be authored
    // separately and can have stronger requirements than the field types.
    generics = with_predicates(
        &generics,
        [match selected {
            OwnershipTrait::Clone => parse_quote!(Self: ::core::marker::Sized),
            OwnershipTrait::Copy => parse_quote!(Self: ::core::clone::Clone),
        }],
    );

    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let methods = match selected {
        OwnershipTrait::Clone => {
            let body = clone_body(&input);
            quote! {
                fn clone(&self) -> Self {
                    #body
                }
            }
        }
        OwnershipTrait::Copy => TokenStream::new(),
    };
    let bound_use = if authored_bounds {
        crate::bound_liveness::expand(
            name,
            &generics,
            Names::new(&input).fresh("__ErgonomicsExplicitBounds"),
        )
    } else {
        TokenStream::new()
    };
    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #trait_path for #name #type_generics #where_clause {
            #methods
        }
        #bound_use
    })
}

fn clone_body(input: &DeriveInput) -> TokenStream {
    match &input.data {
        Data::Struct(data) => {
            let values = data.fields.iter().enumerate().map(|(index, field)| {
                let member = field
                    .ident
                    .clone()
                    .map(Member::Named)
                    .unwrap_or_else(|| Member::Unnamed(syn::Index::from(index)));
                clone_field(field, quote!(&self.#member))
            });
            construct(quote!(Self), &data.fields, values)
        }
        Data::Enum(data) if data.variants.is_empty() => {
            // References to an empty enum are treated as inhabited for match
            // exhaustiveness. Matching the uninhabited referent needs no move
            // or field access and is valid without an unsafe unreachable arm.
            quote!(match *self {})
        }
        Data::Enum(data) => {
            let mut names = Names::new(input);
            let arms = data.variants.iter().map(|variant| {
                let name = &variant.ident;
                let path = quote!(Self::#name);
                let bindings = variant
                    .fields
                    .iter()
                    .map(|_| names.fresh("__ergonomics_clone_field"))
                    .collect::<Vec<_>>();
                let pattern = construct(
                    path.clone(),
                    &variant.fields,
                    bindings.iter().map(|binding| quote!(ref #binding)),
                );
                let values = variant
                    .fields
                    .iter()
                    .zip(&bindings)
                    .map(|(field, binding)| clone_field(field, quote!(#binding)));
                let result = construct(path, &variant.fields, values);
                // The explicit outer reference resets the binding mode. Its
                // explicit ref bindings work in Rust 2021 and Rust 2024 and
                // cannot be interpreted as value/constant patterns.
                quote!(&#pattern => #result,)
            });
            quote!(match self { #(#arms)* })
        }
        Data::Union(_) => unreachable!("validated struct or enum"),
    }
}

fn clone_field(field: &Field, borrowed: TokenStream) -> TokenStream {
    let ty = &field.ty;
    // Call the selected field's actual Clone, including when it is Copy.
    // Ordinary expression order and unwinding govern partially cloned fields.
    // Retain the authored type's span, but attribute the generated call itself
    // to the derive. Giving the whole call the field's source span makes Clippy
    // treat this deliberate trait call as a handwritten clone_on_copy mistake.
    quote!(<#ty as ::core::clone::Clone>::clone(#borrowed))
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

mod validation;
use validation::*;

#[cfg(test)]
#[path = "ownership_tests.rs"]
mod tests;

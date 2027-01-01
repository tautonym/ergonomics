//! Explicit conversion, parsing, borrowing, and extraction for value wrappers.

use std::collections::HashSet;

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{quote, quote_spanned, ToTokens};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{
    Attribute, Data, DeriveInput, Error, Expr, ExprPath, Field, Fields, GenericParam, Generics,
    Ident, Member, Meta, Token, Type, WherePredicate,
};

#[derive(Clone, Copy)]
enum View {
    Exact,
    Deref,
}

#[derive(Default)]
struct Options {
    from: Option<Span>,
    try_from: Option<ExprPath>,
    from_str: Option<ExprPath>,
    error: Option<Type>,
    as_ref: Option<View>,
    into_inner: Option<Span>,
}

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    reject_misplaced_attributes(&input)?;
    reject_packed(&input.attrs)?;
    let field = single_field(&input)?;
    reject_conditional(&field.attrs)?;
    let options = parse_options(&input)?;
    let member = field
        .ident
        .clone()
        .map(Member::Named)
        .unwrap_or_else(|| Member::Unnamed(syn::Index::from(0)));
    let field_type = &field.ty;
    let owner = owner_type(&input);
    let mut names = Names::new(&input);
    let mut implementations = Vec::new();

    if options.from.is_some() {
        let generics = with_bounds(
            &input.generics,
            [
                ::syn::parse_quote!(Self: ::core::marker::Sized),
                ::syn::parse_quote!(#field_type: ::core::marker::Sized),
            ],
        );
        let (impl_generics, _, where_clause) = generics.split_for_impl();
        let value = names.fresh("__ergonomics_value");
        let constructor = match &member {
            Member::Named(member) => quote!(Self { #member: #value }),
            Member::Unnamed(_) => quote!(Self(#value)),
        };
        implementations.push(quote! {
            impl #impl_generics ::core::convert::From<#field_type> for #owner #where_clause {
                fn from(#value: #field_type) -> Self {
                    #constructor
                }
            }
        });
    }

    if let Some(constructor) = &options.try_from {
        let error = options.error.as_ref().expect("validated error option");
        let generics = with_bounds(
            &input.generics,
            [
                ::syn::parse_quote!(Self: ::core::marker::Sized),
                ::syn::parse_quote!(#field_type: ::core::marker::Sized),
                ::syn::parse_quote!(#error: ::core::marker::Sized),
            ],
        );
        let (impl_generics, _, where_clause) = generics.split_for_impl();
        let value = names.fresh("__ergonomics_value");
        // The selected function owns validation and normalization. Return its
        // exact Result rather than validating a borrow and rebuilding a value.
        let call = quote_spanned!(constructor.span()=> (#constructor)(#value));
        implementations.push(quote! {
            impl #impl_generics ::core::convert::TryFrom<#field_type> for #owner #where_clause {
                type Error = #error;

                fn try_from(#value: #field_type) -> ::core::result::Result<Self, Self::Error> {
                    #call
                }
            }
        });
    }

    if let Some(parser) = &options.from_str {
        let error = options.error.as_ref().expect("validated error option");
        let generics = with_bounds(
            &input.generics,
            [
                ::syn::parse_quote!(Self: ::core::marker::Sized),
                ::syn::parse_quote!(#error: ::core::marker::Sized),
            ],
        );
        let (impl_generics, _, where_clause) = generics.split_for_impl();
        let value = names.fresh("__ergonomics_input");
        // This is the standard fresh input borrow from FromStr. No relationship
        // to a wrapper's stored lifetimes is invented and no inner parsing or
        // Into conversion is inserted.
        let call = quote_spanned!(parser.span()=> (#parser)(#value));
        implementations.push(quote! {
            impl #impl_generics ::core::str::FromStr for #owner #where_clause {
                type Err = #error;

                fn from_str(#value: &::core::primitive::str) -> ::core::result::Result<Self, Self::Err> {
                    #call
                }
            }
        });
    }

    if let Some(view) = options.as_ref {
        let (generics, target, body) = match view {
            View::Exact => (
                input.generics.clone(),
                quote!(#field_type),
                quote!(&self.#member),
            ),
            View::Deref => (
                with_bounds(
                    &input.generics,
                    [::syn::parse_quote!(#field_type: ::core::ops::Deref)],
                ),
                quote!(<#field_type as ::core::ops::Deref>::Target),
                quote!(<#field_type as ::core::ops::Deref>::deref(&self.#member)),
            ),
        };
        let (impl_generics, _, where_clause) = generics.split_for_impl();
        implementations.push(quote! {
            impl #impl_generics ::core::convert::AsRef<#target> for #owner #where_clause {
                fn as_ref(&self) -> &#target {
                    #body
                }
            }
        });
    }

    if options.into_inner.is_some() {
        let (impl_generics, _, where_clause) = input.generics.split_for_impl();
        let visibility = &input.vis;
        let documentation = field
            .attrs
            .iter()
            .filter(|attribute| attribute.path().is_ident("doc"));
        implementations.push(quote! {
            impl #impl_generics #owner #where_clause {
                #(#documentation)*
                /// Consumes this wrapper and returns its field by ordinary field access.
                ///
                /// No clone, replacement, or destructor bypass is inserted. Rust's
                /// restrictions on moving fields out of a Drop type still apply.
                #visibility fn into_inner(self) -> #field_type
                where
                    Self: ::core::marker::Sized,
                    #field_type: ::core::marker::Sized,
                {
                    self.#member
                }
            }
        });
    }

    Ok(quote!(#(#implementations)*))
}

fn owner_type(input: &DeriveInput) -> TokenStream {
    let name = &input.ident;
    let arguments = input
        .generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Lifetime(parameter) => {
                let name = &parameter.lifetime;
                quote!(#name)
            }
            GenericParam::Type(parameter) => {
                let name = &parameter.ident;
                quote!(#name)
            }
            GenericParam::Const(parameter) => {
                let name = &parameter.ident;
                quote!({ #name })
            }
        });
    if input.generics.params.is_empty() {
        quote!(#name)
    } else {
        quote!(#name<#(#arguments),*>)
    }
}

fn with_bounds<const N: usize>(generics: &Generics, bounds: [WherePredicate; N]) -> Generics {
    let mut generics = generics.clone();
    let mut seen = generics
        .where_clause
        .iter()
        .flat_map(|clause| &clause.predicates)
        .map(|predicate| predicate.to_token_stream().to_string())
        .collect::<HashSet<_>>();
    for bound in bounds {
        if seen.insert(bound.to_token_stream().to_string()) {
            generics.make_where_clause().predicates.push(bound);
        }
    }
    generics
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
                return Ident::new(&name, Span::mixed_site());
            }
            index += 1;
        }
    }
}

mod options;
use options::*;

mod validation;
use validation::*;

#[cfg(test)]
#[path = "value_tests.rs"]
mod tests;

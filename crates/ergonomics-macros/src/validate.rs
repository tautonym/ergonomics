//! Borrowed, ordered validation of explicitly selected record checks.

use std::collections::HashSet;

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{DeriveInput, ExprPath, Ident, Member};

mod field;
mod options;
mod predicate;
mod validation;

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    let data = validation::check(&input)?;
    let options = options::container(&input)?;
    let failure = fresh_binding(&input, "__ergonomics_validation_error");
    let mut checks = Vec::new();
    for (index, field) in data.fields.iter().enumerate() {
        let member = match &field.ident {
            Some(name) => Member::Named(name.clone()),
            None => Member::Unnamed(syn::Index::from(index)),
        };
        match field::parse(field)? {
            Some(field::Checks::Callbacks(functions)) => {
                for function in functions {
                    checks.push(check_call(&function, quote!(&self.#member), &failure));
                }
            }
            Some(field::Checks::Predicate { condition, error }) => {
                checks.push(predicate::expand(
                    &input, field, &member, &condition, &error,
                ));
            }
            None => {}
        }
    }
    for function in &options.checks {
        checks.push(check_call(function, quote!(self), &failure));
    }
    if checks.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Validate needs at least one field callback or record check",
        ));
    }
    let name = &input.ident;
    let method = options
        .name
        .unwrap_or_else(|| Ident::new("validate", name.span()));
    let visibility = options.visibility.as_ref().unwrap_or(&input.vis);
    let error = &options.error;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #name #type_generics #where_clause {
            #[doc = "Run selected field checks, then record checks, in declaration and list order.\n\nReturns the first error without moving fields or converting the error. A predicate's error expression runs only on failure. Each call runs the reached checks anew; authored effects and panics follow ordinary Rust rules."]
            #visibility fn #method(&self) -> ::core::result::Result<(), #error> {
                #(#checks)*
                ::core::result::Result::Ok(())
            }
        }
    })
}

fn check_call(function: &ExprPath, argument: TokenStream, failure: &Ident) -> TokenStream {
    let call = quote_spanned!(function.span()=> (#function)(#argument));
    quote! {
        match #call {
            ::core::result::Result::Ok(()) => {},
            ::core::result::Result::Err(#failure) => {
                return ::core::result::Result::Err(#failure);
            }
        }
    }
}

fn fresh_binding(input: &DeriveInput, stem: &str) -> Ident {
    fn collect(tokens: TokenStream, names: &mut HashSet<String>) {
        for token in tokens {
            match token {
                TokenTree::Ident(name) => {
                    names.insert(name.unraw().to_string());
                }
                TokenTree::Group(group) => collect(group.stream(), names),
                _ => {}
            }
        }
    }
    let mut names = HashSet::new();
    collect(quote!(#input), &mut names);
    let mut binding = stem.to_owned();
    let mut index = 0;
    while names.contains(&binding) {
        binding = format!("{stem}_{index}");
        index += 1;
    }
    Ident::new(&binding, Span::mixed_site())
}

#[cfg(test)]
#[path = "validate_tests.rs"]
mod tests;

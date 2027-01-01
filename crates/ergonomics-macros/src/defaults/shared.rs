//! Explicitly reuse Builder field policies in the owner's Default implementation.

use super::*;
use crate::builder::shared::{self as builder, Policy};
use proc_macro2::{Ident, Span, TokenTree};
use syn::ext::IdentExt;

mod syntax;

pub(super) fn apply(
    input: &DeriveInput,
    fields: &Fields,
    initializers: &mut [Option<Expr>],
) -> syn::Result<()> {
    let mut names = HashSet::new();
    collect_names(input.to_token_stream(), &mut names);
    let evaluate = fresh("__ergonomics_default_value", &mut names);
    let output = fresh("__ErgonomicsDefaultValue", &mut names);
    let factory = fresh("__ergonomics_default_factory", &mut names);
    let name = &input.ident;
    let (_, arguments, _) = input.generics.split_for_impl();
    let owner: syn::Type = parse_quote!(#name #arguments);
    let evaluator = quote! {
        fn #evaluate<#output>(#factory: impl ::core::ops::FnOnce() -> #output) -> #output {
            #factory()
        }
    };

    for (field, initializer) in fields.iter().zip(initializers) {
        let Some(policy) = builder::policy(field)? else {
            continue;
        };
        if initializer.is_some() {
            return Err(Error::new_spanned(
                field,
                "#[default(builder)] cannot combine a field #[default(expression)] with an explicit #[builder(default)] policy; declare one default policy",
            ));
        }
        syntax::field_type(&field.ty)?;
        if let Policy::Expression(mut expression) = policy {
            syntax::expression(&expression)?;
            builder::normalize(&mut expression, owner.clone())?;
            let ty = &field.ty;
            // Resolve has the same FnOnce() -> FieldType requirement in Builder.
            // Retain that expected return type for coercions and closure-local
            // return / ? without relocating legacy #[default] expressions.
            // Keep this helper out of adjacent legacy initializer scopes,
            // including names that their expression macros may introduce.
            *initializer = Some(parse_quote!({
                #evaluator
                #evaluate::<#ty>(|| #expression)
            }));
        }
    }

    Ok(())
}

fn collect_names(tokens: TokenStream, names: &mut HashSet<String>) {
    for token in tokens {
        match token {
            TokenTree::Ident(ident) => {
                names.insert(ident.unraw().to_string());
            }
            TokenTree::Group(group) => collect_names(group.stream(), names),
            TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
    }
}

fn fresh(prefix: &str, names: &mut HashSet<String>) -> Ident {
    let mut name = prefix.to_owned();
    let mut index = 0;
    while !names.insert(name.clone()) {
        index += 1;
        name = format!("{prefix}{index}");
    }
    Ident::new(&name, Span::mixed_site())
}

//! Borrow explicitly selected fields through fixed-size, compiler-checked views.

use std::collections::{HashMap, HashSet};

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{DeriveInput, Error, Ident, Member};

mod options;
mod validation;

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    let data = validation::check(&input)?;
    let declarations = options::declarations(&input.attrs)?;
    if declarations.is_empty() {
        return Err(Error::new_spanned(
            &input.ident,
            "FieldGroup needs at least one #[group(name = method, item = &Type)] declaration",
        ));
    }
    let mut generated = HashMap::new();
    let mut groups = HashMap::new();
    for (index, declaration) in declarations.iter().enumerate() {
        register(&mut generated, &declaration.name)?;
        if let Some(count) = &declaration.count {
            register(&mut generated, count)?;
        }
        groups.insert(declaration.name.unraw().to_string(), index);
    }

    let mut members = vec![Vec::new(); declarations.len()];
    for (index, field) in data.fields.iter().enumerate() {
        let member = match &field.ident {
            Some(name) => Member::Named(name.clone()),
            None => Member::Unnamed(syn::Index::from(index)),
        };
        let mut selected = HashSet::new();
        for name in options::memberships(&field.attrs)? {
            let key = name.unraw().to_string();
            let Some(group) = groups.get(&key) else {
                return Err(Error::new_spanned(
                    name,
                    format!("unknown FieldGroup `{key}`; declare it on the struct"),
                ));
            };
            if !selected.insert(key.clone()) {
                return Err(Error::new_spanned(
                    name,
                    format!("duplicate membership in FieldGroup `{key}`"),
                ));
            }
            members[*group].push(member.clone());
        }
    }

    let items = declarations.iter().zip(members).map(|(group, members)| {
        let method = &group.name;
        let item = &group.item;
        let visibility = group.visibility.as_ref().unwrap_or(&input.vis);
        let length = members.len();
        let count = group.count.as_ref().map(|name| {
            quote! {
                /// Number of active fields in the selected borrowed group.
                #visibility const #name: ::core::primitive::usize = #length;
            }
        });
        quote! {
            #count

            /// Borrow selected fields in declaration order; no cloning or allocation is generated.
            /// The array length and optional count use the same feature-selected field list.
            #visibility fn #method(&self) -> [#item; #length] {
                [#(&self.#members),*]
            }
        }
    });
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #name #type_generics #where_clause {
            #(#items)*
        }
    })
}

fn register(names: &mut HashMap<String, Span>, name: &Ident) -> syn::Result<()> {
    let key = name.unraw().to_string();
    if let Some(previous) = names.insert(key.clone(), name.span()) {
        let mut error = Error::new_spanned(
            name,
            format!("FieldGroup would generate `{key}` more than once"),
        );
        error.combine(Error::new(previous, "the first generated item is here"));
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
#[path = "field_group_tests.rs"]
mod tests;

//! Select receiver methods and reserve predictable public entry/type names.

use std::collections::HashSet;

use proc_macro2::Ident;
use quote::format_ident;
use syn::ext::IdentExt;
use syn::{Error, FnArg, ImplItem, ItemImpl, PathArguments, Type, TypePath};

use super::{attributes, marked, marker, signature};

pub(super) fn owner(implementation: &ItemImpl) -> syn::Result<TypePath> {
    let mut owner = implementation.self_ty.as_ref().clone();
    signature::Types::check(&mut owner, signature::Position::Owner, None)?;
    match owner {
        Type::Path(owner)
            if owner.qself.is_none()
                && !owner.path.is_ident("Self")
                && owner.path.segments.iter().all(|segment| {
                    !matches!(segment.arguments, PathArguments::Parenthesized(_))
                }) =>
        {
            Ok(owner)
        }
        owner => Err(Error::new_spanned(
            owner,
            "method builders require a named owner type, such as impl<T> Store<T>",
        )),
    }
}

pub(super) fn names(owner: &TypePath, method: &Ident) -> (Ident, Ident, Ident) {
    let owner_name = owner
        .path
        .segments
        .last()
        .expect("nonempty owner path")
        .ident
        .unraw();
    let source = method.unraw().to_string();
    let leading = source
        .chars()
        .take_while(|character| *character == '_')
        .count();
    let mut operation = "_".repeat(leading);
    for word in source[leading..].split('_') {
        let mut characters = word.chars();
        if let Some(first) = characters.next() {
            operation.extend(first.to_uppercase());
            operation.extend(characters);
        }
    }
    (
        format_ident!("{owner_name}{operation}", span = method.span()),
        format_ident!("{owner_name}{operation}Builder", span = method.span()),
        format_ident!("{}_builder", method.unraw(), span = method.span()),
    )
}

pub(super) fn methods(implementation: &ItemImpl, owner: &TypePath) -> syn::Result<Vec<usize>> {
    let mut selected = Vec::new();
    let mut existing = HashSet::new();
    for item in &implementation.items {
        if let ImplItem::Fn(method) = item {
            if !method.attrs.iter().any(|attribute| {
                attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr")
            }) {
                existing.insert(method.sig.ident.unraw().to_string());
            }
        }
    }
    let mut builders = HashSet::new();
    for (index, item) in implementation.items.iter().enumerate() {
        let ImplItem::Fn(method) = item else { continue };
        if !marker(&method.attrs)? {
            if method.sig.inputs.iter().any(|argument| match argument {
                FnArg::Receiver(value) => marked(&value.attrs),
                FnArg::Typed(value) => marked(&value.attrs),
            }) {
                return Err(Error::new_spanned(
                    &method.sig,
                    "parameter builder options require a method or constructor marked #[builder]",
                ));
            }
            continue;
        }
        if method.sig.receiver().is_none() {
            continue;
        }
        attributes::check(&method.attrs, attributes::Site::Method)?;
        let (_, builder, entry) = names(owner, &method.sig.ident);
        if existing.contains(&entry.unraw().to_string()) {
            return Err(Error::new_spanned(
                &method.sig.ident,
                format!(
                    "generated method builder entry `{entry}` conflicts with an existing method"
                ),
            ));
        }
        if !builders.insert(builder.unraw().to_string()) {
            return Err(Error::new_spanned(&method.sig.ident,
                format!("generated method builder type `{builder}` conflicts with another selected method")));
        }
        existing.insert(entry.unraw().to_string());
        selected.push(index);
    }
    Ok(selected)
}

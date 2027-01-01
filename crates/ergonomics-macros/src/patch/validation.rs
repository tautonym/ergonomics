//! Select fields and reject ambiguous generated names before emission.

use std::collections::HashMap;

use proc_macro2::Span;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::visit_mut::VisitMut;
use syn::{
    parse_quote, Attribute, Data, DeriveInput, Error, Fields, GenericParam, Meta, Token, Type,
};

use super::{lookup, normalize, options, Model, SelectedField};

pub(super) fn model(input: DeriveInput) -> syn::Result<Model> {
    reject_packed(&input.attrs)?;
    let mut options = options::container(&input.attrs)?;
    let named = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => return Err(named_error(&input)),
        },
        _ => return Err(named_error(&input)),
    };
    let name = options.name.clone().unwrap_or_else(|| {
        format_ident!("{}Patch", input.ident.unraw(), span = input.ident.span())
    });
    let error_name = format_ident!("{}Error", name.unraw(), span = name.span());
    for parameter in &input.generics.params {
        let attributes = match parameter {
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
        };
        for attribute in attributes {
            if !["doc", "allow", "warn", "deny", "forbid"]
                .iter()
                .any(|name| attribute.path().is_ident(name))
            {
                return Err(Error::new_spanned(
                    attribute,
                    "Patch generic parameters accept only documentation and standard lint attributes",
                ));
            }
        }
        if let GenericParam::Type(parameter) = parameter {
            if parameter.ident == name
                || parameter.ident == error_name
                || parameter.ident == input.ident
            {
                return Err(Error::new_spanned(
                    &parameter.ident,
                    "Patch owner and companion type names must not be shadowed by type parameters",
                ));
            }
        }
    }
    let owner_name = &input.ident;
    let (_, arguments, _) = input.generics.split_for_impl();
    let target: Type = syn::parse2(quote!(#owner_name #arguments))?;
    let mut normalizer = normalize::Normalize::new(&target);
    let mut generics = input.generics.clone();
    normalizer.visit_generics_mut(&mut generics);
    if let Some(path) = &mut options.validate {
        if !path.attrs.is_empty() {
            return Err(Error::new_spanned(
                path,
                "Patch validator requires an attribute-free function path",
            ));
        }
        normalizer.visit_expr_path_mut(path);
    }
    if let Some(error) = &mut options.error {
        normalizer.visit_type_mut(error);
    }
    lookup::validation::normalize_error(&mut options.lookup, &mut normalizer)?;
    let mut names = HashMap::new();
    for reserved in ["new", "default", "is_empty", "apply", "try_apply"] {
        names.insert(reserved.to_owned(), input.ident.span());
    }
    if options.lookup.is_some() {
        names.insert("try_from_lookup".to_owned(), input.ident.span());
    }
    if options.pair {
        names.insert("try_from_pair".to_owned(), input.ident.span());
    }
    let mut fields = Vec::new();
    let mut keys = HashMap::new();
    for original in named {
        let Some(mut field_options) = options::field(original)? else {
            continue;
        };
        for attribute in &original.attrs {
            if attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr") {
                return Err(Error::new_spanned(
                    attribute,
                    "Patch does not support remaining conditional attributes on selected fields",
                ));
            }
        }
        let mut field = original.clone();
        normalizer.visit_type_mut(&mut field.ty);
        let lookup = lookup::validation::field(
            &mut field_options,
            options.lookup.is_some(),
            &field.ty,
            &mut normalizer,
            &mut keys,
        )?;
        let field_name = field.ident.as_ref().expect("named field");
        let method = field_options.name.unwrap_or_else(|| field_name.clone());
        register_name(&mut names, &method)?;
        let optional = options::option_inner(&field.ty);
        if optional.is_some() {
            register_name(&mut names, &format_ident!("maybe_{}", method.unraw()))?;
            register_name(&mut names, &format_ident!("clear_{}", method.unraw()))?;
        }
        let slot = format_ident!("__ergonomics_field_{}", fields.len());
        let ty = &field.ty;
        generics
            .make_where_clause()
            .predicates
            .push(parse_quote!(#ty: ::core::marker::Sized));
        fields.push(SelectedField {
            field,
            slot,
            method,
            optional,
            into: field_options.into.is_some(),
            lookup,
        });
    }
    normalizer.finish()?;
    if fields.is_empty() {
        return Err(Error::new_spanned(
            &input.ident,
            "Patch needs at least one field selected with #[patch]",
        ));
    }
    if options.lookup.is_some() && keys.is_empty() {
        return Err(Error::new_spanned(
            &input.ident,
            "Patch lookup needs at least one field with `key = \"...\"` and `parse = path`",
        ));
    }
    Ok(Model {
        binding: normalize::fresh_name(&generics, "__ergonomics_value", &[]),
        owner: normalize::fresh_name(&generics, "__ergonomics_owner", &[]),
        error: normalize::fresh_name(&generics, "__ergonomics_error", &[]),
        error_parameter: normalize::fresh_name(
            &generics,
            "__ErgonomicsPatchError",
            &[&input.ident, &name, &error_name],
        ),
        input,
        options,
        name,
        error_name,
        target,
        generics,
        fields,
    })
}

fn named_error(input: &DeriveInput) -> Error {
    Error::new_spanned(&input.ident, "Patch supports structs with named fields")
}

fn register_name(names: &mut HashMap<String, Span>, name: &syn::Ident) -> syn::Result<()> {
    let key = name.unraw().to_string();
    if let Some(previous) = names.get(&key) {
        let mut error = Error::new(
            name.span(),
            format!("Patch generated method `{key}` is reserved or requested more than once"),
        );
        error.combine(Error::new(
            *previous,
            "the previous method or reserved Patch surface is here",
        ));
        return Err(error);
    }
    names.insert(key, name.span());
    Ok(())
}

fn reject_packed(attributes: &[Attribute]) -> syn::Result<()> {
    for attribute in attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("repr"))
    {
        let representations =
            attribute.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
        if let Some(packed) = representations
            .iter()
            .find(|representation| representation.path().is_ident("packed"))
        {
            return Err(Error::new_spanned(
                packed,
                "Patch does not support #[repr(packed)] structs",
            ));
        }
    }
    Ok(())
}

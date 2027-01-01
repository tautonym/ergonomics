//! Validate the construction boundary before emitting either companion item.

use proc_macro2::Span;
use quote::quote;
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::visit_mut::VisitMut;
use syn::{
    Attribute, Data, DeriveInput, Error, Fields, GenericParam, Ident, Meta, Token, Visibility,
};

use super::normalize::{arguments, Names, Normalize};
use super::Model;

pub(super) fn model(input: DeriveInput) -> syn::Result<Model> {
    reject_misplaced(&input)?;
    reject_conditional(&input.attrs)?;
    reject_packed(&input.attrs)?;
    let field = match &input.data {
        Data::Struct(data)
            if matches!(&data.fields, Fields::Named(_) | Fields::Unnamed(_))
                && data.fields.len() == 1 =>
        {
            data.fields.iter().next().expect("one field").clone()
        }
        _ => {
            return Err(Error::new_spanned(
                &input.ident,
                "Validated supports structs with exactly one named or tuple field",
            ))
        }
    };
    if !matches!(&field.vis, Visibility::Inherited) {
        return Err(Error::new_spanned(
            &field.vis,
            "Validated requires a private field with inherited visibility",
        ));
    }
    reject_conditional(&field.attrs)?;
    let options = super::options::parse(&input)?;
    let name = &input.ident;
    let arguments = arguments(&input.generics);
    let target = if arguments.is_empty() {
        syn::parse2(quote!(#name))?
    } else {
        syn::parse2(quote!(#name<#(#arguments),*>))?
    };
    let rejection = Ident::new(&format!("{}Rejection", name.unraw()), Span::call_site());
    let mut names = Names::new(&input);
    let error_parameter = names.fresh("__ErgonomicsValidationError");
    let mut rejection_generics = input.generics.clone();
    let mut rejection_field = field.ty.clone();
    let mut normalized_error = options.error.clone();
    let mut normalize = Normalize::new(&target);
    normalize.visit_generics_mut(&mut rejection_generics);
    normalize.visit_type_mut(&mut rejection_field);
    normalize.visit_type_mut(&mut normalized_error);
    normalize.finish()?;
    rejection_generics
        .params
        .push(syn::parse_quote!(#error_parameter = #normalized_error));
    let predicates = &mut rejection_generics.make_where_clause().predicates;
    predicates.push(syn::parse_quote!(#target: ::core::marker::Sized));
    predicates.push(syn::parse_quote!(#rejection_field: ::core::marker::Sized));
    Ok(Model {
        input,
        field,
        options,
        target,
        rejection,
        rejection_generics,
        rejection_field,
        error_parameter,
        value: names.fresh("__ergonomics_value"),
        failure: names.fresh("__ergonomics_failure"),
        formatter: names.fresh("__ergonomics_formatter"),
    })
}

fn reject_misplaced(input: &DeriveInput) -> syn::Result<()> {
    let reject = |attributes: &[Attribute]| -> syn::Result<()> {
        if let Some(attribute) = attributes
            .iter()
            .find(|item| item.path().is_ident("validated"))
        {
            return Err(Error::new_spanned(
                attribute,
                "put #[validated(...)] on the wrapper struct, not on fields or generic parameters",
            ));
        }
        reject_conditional(attributes)
    };
    for parameter in &input.generics.params {
        reject(match parameter {
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
        })?;
    }
    match &input.data {
        Data::Struct(data) => {
            for field in &data.fields {
                reject(&field.attrs)?;
            }
        }
        Data::Enum(data) => {
            for variant in &data.variants {
                reject(&variant.attrs)?;
                for field in &variant.fields {
                    reject(&field.attrs)?;
                }
            }
        }
        Data::Union(data) => {
            for field in &data.fields.named {
                reject(&field.attrs)?;
            }
        }
    }
    Ok(())
}

fn reject_conditional(attributes: &[Attribute]) -> syn::Result<()> {
    if let Some(attribute) = attributes
        .iter()
        .find(|item| item.path().is_ident("cfg") || item.path().is_ident("cfg_attr"))
    {
        return Err(Error::new_spanned(
            attribute,
            "Validated does not support remaining conditional attributes",
        ));
    }
    Ok(())
}

fn reject_packed(attributes: &[Attribute]) -> syn::Result<()> {
    for attribute in attributes
        .iter()
        .filter(|item| item.path().is_ident("repr"))
    {
        let representations =
            attribute.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
        if let Some(packed) = representations
            .iter()
            .find(|item| item.path().is_ident("packed"))
        {
            return Err(Error::new_spanned(
                packed,
                "Validated does not support #[repr(packed)] structs",
            ));
        }
    }
    Ok(())
}

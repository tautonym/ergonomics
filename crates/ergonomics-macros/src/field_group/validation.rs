//! Enforce the shared-borrow and selected-layout boundary before emission.

use syn::punctuated::Punctuated;
use syn::{Attribute, Data, DataStruct, DeriveInput, Error, Fields, GenericParam, Meta, Token};

pub(super) fn check(input: &DeriveInput) -> syn::Result<&DataStruct> {
    reject_conditional(&input.attrs)?;
    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(
            &input.ident,
            "FieldGroup supports named and tuple structs",
        ));
    };
    if matches!(data.fields, Fields::Unit) {
        return Err(Error::new_spanned(
            &input.ident,
            "FieldGroup supports named and tuple structs",
        ));
    }
    for attribute in input
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("repr"))
    {
        let representations =
            attribute.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
        if let Some(packed) = representations
            .iter()
            .find(|item| item.path().is_ident("packed"))
        {
            return Err(Error::new_spanned(
                packed,
                "FieldGroup does not support #[repr(packed)] structs",
            ));
        }
    }
    for parameter in &input.generics.params {
        let attributes = match parameter {
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
        };
        reject_conditional(attributes)?;
        if let Some(attribute) = attributes.iter().find(|attr| attr.path().is_ident("group")) {
            return Err(Error::new_spanned(
                attribute,
                "put #[group(...)] on the struct or its fields, not generic parameters",
            ));
        }
    }
    for field in &data.fields {
        reject_conditional(&field.attrs)?;
    }
    Ok(data)
}

fn reject_conditional(attributes: &[Attribute]) -> syn::Result<()> {
    if let Some(attribute) = attributes
        .iter()
        .find(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
    {
        return Err(Error::new_spanned(
            attribute,
            "FieldGroup does not support remaining conditional attributes; use the compiler-selected derive boundary",
        ));
    }
    Ok(())
}

//! Check the borrowed record boundary before generating its method.

use syn::punctuated::Punctuated;
use syn::{Attribute, Data, DataStruct, DeriveInput, Error, GenericParam, Meta, Token};

pub(super) fn check(input: &DeriveInput) -> syn::Result<&DataStruct> {
    reject_conditional(&input.attrs)?;
    reject_packed(&input.attrs)?;
    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(
            &input.ident,
            "Validate supports structs",
        ));
    };
    for parameter in &input.generics.params {
        let attributes = match parameter {
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
        };
        reject_conditional(attributes)?;
        if let Some(attribute) = attributes
            .iter()
            .find(|item| item.path().is_ident("validate"))
        {
            return Err(Error::new_spanned(
                attribute,
                "put #[validate(...)] on the struct or selected fields, not generic parameters",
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
        .find(|item| item.path().is_ident("cfg") || item.path().is_ident("cfg_attr"))
    {
        return Err(Error::new_spanned(
            attribute,
            "Validate does not support remaining conditional attributes; gate the complete declaration instead",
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
                "Validate does not support #[repr(packed)] structs",
            ));
        }
    }
    Ok(())
}

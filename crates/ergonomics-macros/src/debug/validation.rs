use syn::punctuated::Punctuated;
use syn::{Attribute, Data, DeriveInput, Error, GenericParam, Meta, Token};

pub(super) fn validate_shape(input: &DeriveInput) -> syn::Result<()> {
    for parameter in &input.generics.params {
        let attributes = match parameter {
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
        };
        reject_policy(attributes)?;
        reject_conditional(attributes)?;
    }
    match &input.data {
        Data::Struct(data) => {
            for field in &data.fields {
                reject_conditional(&field.attrs)?;
            }
        }
        Data::Enum(data) => {
            for variant in &data.variants {
                reject_conditional(&variant.attrs)?;
                for field in &variant.fields {
                    reject_conditional(&field.attrs)?;
                }
            }
        }
        Data::Union(_) => {
            return Err(Error::new_spanned(
                &input.ident,
                "Debug supports structs and enums, not unions",
            ));
        }
    }
    for attribute in input
        .attrs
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
                "Debug does not support #[repr(packed)] types",
            ));
        }
    }
    Ok(())
}

fn reject_policy(attributes: &[Attribute]) -> syn::Result<()> {
    if let Some(attribute) = attributes
        .iter()
        .find(|attribute| attribute.path().is_ident("debug"))
    {
        return Err(Error::new_spanned(
            attribute,
            "Debug policies are not supported on generic parameters",
        ));
    }
    Ok(())
}

fn reject_conditional(attributes: &[Attribute]) -> syn::Result<()> {
    if let Some(attribute) = attributes
        .iter()
        .find(|attribute| attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr"))
    {
        return Err(Error::new_spanned(
            attribute,
            "Debug does not support remaining conditional attributes on fields, variants, or generic parameters",
        ));
    }
    Ok(())
}

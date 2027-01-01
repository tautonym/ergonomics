use super::*;

pub(super) fn single_field(input: &DeriveInput) -> syn::Result<&Field> {
    if let Data::Struct(data) = &input.data {
        if matches!(&data.fields, Fields::Named(_) | Fields::Unnamed(_)) && data.fields.len() == 1 {
            return Ok(data.fields.iter().next().expect("one field"));
        }
    }
    Err(Error::new_spanned(
        &input.ident,
        "Value supports structs with exactly one named or tuple field",
    ))
}

pub(super) fn reject_misplaced_attributes(input: &DeriveInput) -> syn::Result<()> {
    let reject = |attributes: &[Attribute]| -> syn::Result<()> {
        if let Some(attribute) = attributes
            .iter()
            .find(|attribute| attribute.path().is_ident("value"))
        {
            return Err(Error::new_spanned(
                attribute,
                "put #[value(...)] on the wrapper struct, not on fields or generic parameters",
            ));
        }
        Ok(())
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

pub(super) fn reject_conditional(attributes: &[Attribute]) -> syn::Result<()> {
    if let Some(attribute) = attributes
        .iter()
        .find(|attribute| attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr"))
    {
        return Err(Error::new_spanned(
            attribute,
            "Value does not support remaining conditional attributes on its field",
        ));
    }
    Ok(())
}

pub(super) fn reject_packed(attributes: &[Attribute]) -> syn::Result<()> {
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
                "Value does not support #[repr(packed)] structs",
            ));
        }
    }
    Ok(())
}

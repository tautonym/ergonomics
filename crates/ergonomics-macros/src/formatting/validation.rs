use super::*;

pub(super) fn matching_attribute<'a>(
    attributes: &'a [Attribute],
    name: &str,
) -> Option<&'a Attribute> {
    attributes
        .iter()
        .find(|attribute| attribute.path().is_ident(name))
}

pub(super) fn validate_fields(fields: &Fields, attribute_name: &str) -> syn::Result<()> {
    for field in fields {
        if let Some(attribute) = matching_attribute(&field.attrs, attribute_name) {
            return Err(Error::new_spanned(
                attribute,
                format!(
                    "put #[{attribute_name}(...)] on the struct or enum variant, not on a field"
                ),
            ));
        }
        reject_conditional(&field.attrs, attribute_name, "fields")?;
    }
    Ok(())
}

pub(super) fn reject_generic_attributes(
    input: &DeriveInput,
    attribute_name: &str,
) -> syn::Result<()> {
    for parameter in &input.generics.params {
        let attributes = match parameter {
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
        };
        if let Some(attribute) = matching_attribute(attributes, attribute_name) {
            return Err(Error::new_spanned(
                attribute,
                format!(
                    "put #[{attribute_name}(...)] on a struct or enum variant, not on a generic parameter"
                ),
            ));
        }
    }
    Ok(())
}

pub(super) fn reject_conditional(
    attributes: &[Attribute],
    attribute_name: &str,
    location: &str,
) -> syn::Result<()> {
    if let Some(attribute) = attributes
        .iter()
        .find(|attribute| attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr"))
    {
        return Err(Error::new_spanned(
            attribute,
            format!(
                "{} does not support remaining conditional attributes on {location}",
                derive_name(attribute_name)
            ),
        ));
    }
    Ok(())
}

pub(super) fn reject_packed(input: &DeriveInput, attribute_name: &str) -> syn::Result<()> {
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
                format!(
                    "{} does not support #[repr(packed)] structs",
                    derive_name(attribute_name)
                ),
            ));
        }
    }
    Ok(())
}

pub(super) fn derive_name(attribute_name: &str) -> &str {
    if attribute_name == "error" {
        "Error"
    } else {
        "Display"
    }
}

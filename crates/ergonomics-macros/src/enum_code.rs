//! Explicit, stable string codes for ordinary unit enums.

use std::collections::HashMap;

use proc_macro2::{Ident, Span, TokenStream};
use syn::ext::IdentExt;
use syn::{Attribute, Data, DeriveInput, Error, Fields, GenericParam, LitStr, Variant};

mod catalog;
mod emission;
mod options;
mod parse_error;

#[derive(Default)]
struct Options {
    display: bool,
    from_str: bool,
    catalog: bool,
}

struct Code<'a> {
    variant: &'a Variant,
    canonical: LitStr,
    aliases: Vec<LitStr>,
}

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    let Data::Enum(data) = &input.data else {
        return Err(Error::new_spanned(&input.ident, "EnumCode supports enums"));
    };
    if data.variants.is_empty() {
        return Err(Error::new_spanned(
            &input.ident,
            "EnumCode requires at least one unit variant",
        ));
    }
    reject_conditional(&input.attrs)?;
    let options = options::container(&input.attrs)?;
    validate_generics(&input, &options)?;
    let mut strings = HashMap::<String, Span>::new();
    let mut codes = Vec::new();
    for variant in &data.variants {
        reject_conditional(&variant.attrs)?;
        for field in &variant.fields {
            if let Some(attribute) = field.attrs.iter().find(|attr| attr.path().is_ident("code")) {
                return Err(Error::new_spanned(
                    attribute,
                    "put #[code(...)] on the enum or unit variants, not on fields",
                ));
            }
        }
        if !matches!(variant.fields, Fields::Unit) {
            return Err(Error::new_spanned(
                &variant.fields,
                "EnumCode supports only unit variants; payloads need an explicit parser",
            ));
        }
        let name = variant.ident.unraw().to_string();
        if ["as_str", "parse_code", "CODES"].contains(&name.as_str())
            || (options.catalog && ["ALL", "COUNT", "index", "from_index"].contains(&name.as_str()))
        {
            return Err(Error::new_spanned(
                &variant.ident,
                format!("EnumCode variant name conflicts with generated associated item `{name}`"),
            ));
        }
        let code = options::variant(variant)?;
        for literal in std::iter::once(&code.canonical).chain(&code.aliases) {
            if let Some(previous) = strings.insert(literal.value(), literal.span()) {
                let mut error = Error::new_spanned(
                    literal,
                    format!("duplicate EnumCode string {:?}", literal.value()),
                );
                error.combine(Error::new(previous, "first declared here"));
                return Err(error);
            }
        }
        codes.push(code);
    }
    Ok(emission::expand(&input, &options, &codes))
}

fn validate_generics(input: &DeriveInput, options: &Options) -> syn::Result<()> {
    let error_name = format!("{}ParseError", input.ident.unraw());
    for parameter in &input.generics.params {
        let attributes = match parameter {
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Type(parameter) => {
                let name = parameter.ident.unraw().to_string();
                if input.ident.unraw() == name || (options.from_str && name == error_name) {
                    return Err(Error::new_spanned(
                        &parameter.ident,
                        "EnumCode type parameters cannot shadow the enum or its error companion",
                    ));
                }
                &parameter.attrs
            }
            GenericParam::Const(parameter) => &parameter.attrs,
        };
        if let Some(attribute) = attributes.iter().find(|attr| attr.path().is_ident("code")) {
            return Err(Error::new_spanned(
                attribute,
                "put #[code(...)] on the enum or unit variants, not on generic parameters",
            ));
        }
        reject_conditional(attributes)?;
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
            "EnumCode does not support remaining conditional attributes; gate a complete enum or module",
        ));
    }
    Ok(())
}

fn fresh_binding(input: &DeriveInput, stem: &str) -> Ident {
    let mut names = vec![input.ident.unraw().to_string()];
    names.extend(
        input
            .generics
            .params
            .iter()
            .map(|parameter| match parameter {
                GenericParam::Lifetime(parameter) => parameter.lifetime.ident.unraw().to_string(),
                GenericParam::Type(parameter) => parameter.ident.unraw().to_string(),
                GenericParam::Const(parameter) => parameter.ident.unraw().to_string(),
            }),
    );
    if let Data::Enum(data) = &input.data {
        names.extend(
            data.variants
                .iter()
                .map(|variant| variant.ident.unraw().to_string()),
        );
    }
    let mut name = stem.to_owned();
    let mut index = 0;
    while names.contains(&name) {
        name = format!("{stem}_{index}");
        index += 1;
    }
    Ident::new(&name, Span::mixed_site())
}

#[cfg(test)]
#[path = "enum_code_tests.rs"]
mod tests;

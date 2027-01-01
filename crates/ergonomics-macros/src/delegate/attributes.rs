//! Retain supported attributes once, without changing their authored scope.

use syn::{Attribute, Error, GenericParam, Generics};

#[derive(Clone, Copy)]
pub(super) enum Site {
    Group,
    Method,
    Parameter,
}

pub(super) fn check(attributes: &[Attribute], site: Site) -> syn::Result<()> {
    for attribute in attributes {
        let path = attribute.path();
        if path.is_ident("cfg") || path.is_ident("cfg_attr") {
            return Err(Error::new_spanned(
                attribute,
                "delegate does not support remaining cfg or cfg_attr on the impl, selected signatures, or their parameters; gate the complete impl or module before expansion",
            ));
        }
        if path.is_ident("delegate") {
            return Err(helper_error(attribute));
        }
        let common = ["doc", "allow", "warn", "deny", "forbid", "expect"]
            .iter()
            .any(|name| path.is_ident(name));
        let callable = matches!(site, Site::Method)
            && ["must_use", "deprecated", "track_caller", "inline", "cold"]
                .iter()
                .any(|name| path.is_ident(name));
        if !common && !callable {
            return Err(Error::new_spanned(
                attribute,
                "unsupported delegate attribute at this site; use documentation, lint, and method attributes",
            ));
        }
    }
    Ok(())
}

pub(super) fn check_generics(generics: &Generics) -> syn::Result<()> {
    for parameter in &generics.params {
        let attrs = match parameter {
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
        };
        check(attrs, Site::Parameter)?;
    }
    Ok(())
}

pub(super) fn reject_helper(attributes: &[Attribute]) -> syn::Result<()> {
    if let Some(attribute) = attributes
        .iter()
        .find(|attribute| attribute.path().is_ident("delegate"))
    {
        return Err(helper_error(attribute));
    }
    Ok(())
}

fn helper_error(attribute: &Attribute) -> Error {
    Error::new_spanned(
        attribute,
        "put #[delegate(...)] only on a signature-only method ending in `;`",
    )
}

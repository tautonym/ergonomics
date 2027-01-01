//! Validate attributes whose meaning survives the generated call boundary.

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
            return Err(Error::new_spanned(attribute,
                "method builders do not support remaining cfg or cfg_attr; gate the complete impl or module before expansion"));
        }
        if path.is_ident("expect") {
            return Err(Error::new_spanned(
                attribute,
                "method builders do not duplicate #[expect]; qualify lint expectations separately",
            ));
        }
        let common = ["doc", "allow", "warn", "deny", "forbid"]
            .iter()
            .any(|name| path.is_ident(name));
        let method = matches!(site, Site::Method)
            && [
                "builder",
                "must_use",
                "deprecated",
                "track_caller",
                "inline",
                "cold",
            ]
            .iter()
            .any(|name| path.is_ident(name));
        let input = matches!(site, Site::Parameter) && path.is_ident("builder");
        if !common && !method && !input {
            return Err(Error::new_spanned(
                attribute,
                "unsupported method builder attribute at this site",
            ));
        }
    }
    Ok(())
}

pub(super) fn generics(generics: &Generics) -> syn::Result<()> {
    for parameter in &generics.params {
        let (attributes, defaulted) = match parameter {
            GenericParam::Lifetime(value) => (&value.attrs, false),
            GenericParam::Type(value) => (&value.attrs, value.default.is_some()),
            GenericParam::Const(value) => (&value.attrs, value.default.is_some()),
        };
        check(attributes, Site::Group)?;
        if defaulted {
            return Err(Error::new_spanned(
                parameter,
                "method builders require generic parameters without defaults",
            ));
        }
    }
    Ok(())
}

//! Keep public contract attributes on declarations and code attributes on bodies.

use syn::{Attribute, Error};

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
                "extension does not support remaining cfg or cfg_attr attributes; gate the complete group or module before expansion",
            ));
        }
        if path.is_ident("expect") {
            return Err(Error::new_spanned(
                attribute,
                "extension does not duplicate #[expect] attributes; qualify lint expectations separately",
            ));
        }
        let common = path.is_ident("doc") || is_lint(attribute);
        let method = matches!(site, Site::Method)
            && ["must_use", "deprecated", "track_caller", "inline", "cold"]
                .iter()
                .any(|name| path.is_ident(name));
        if !common && !method {
            return Err(Error::new_spanned(
                attribute,
                "unsupported extension attribute at this site; use documented documentation, lint, and method attributes",
            ));
        }
    }
    Ok(())
}

pub(super) fn declaration(attributes: &[Attribute]) -> Vec<Attribute> {
    attributes
        .iter()
        .filter(|attribute| {
            !attribute.path().is_ident("inline") && !attribute.path().is_ident("cold")
        })
        .cloned()
        .collect()
}

pub(super) fn implementation(attributes: &[Attribute]) -> Vec<Attribute> {
    attributes
        .iter()
        .filter(|attribute| {
            is_lint(attribute)
                || ["inline", "cold", "track_caller"]
                    .iter()
                    .any(|name| attribute.path().is_ident(name))
        })
        .cloned()
        .collect()
}

fn is_lint(attribute: &Attribute) -> bool {
    ["allow", "warn", "deny", "forbid"]
        .iter()
        .any(|name| attribute.path().is_ident(name))
}

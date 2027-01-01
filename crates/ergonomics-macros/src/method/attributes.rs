//! Route deliberately supported attributes once to each public call form.

use syn::{Attribute, Error};

#[derive(Clone, Copy)]
pub(super) enum AttributeSite {
    Function,
    Parameter,
}

pub(super) fn check_async_attributes(attributes: &[Attribute]) -> syn::Result<()> {
    for attribute in attributes {
        if attribute.path().is_ident("track_caller") {
            return Err(Error::new_spanned(
                attribute,
                "method does not support track_caller on async functions; caller tracking is ineffective for native async functions",
            ));
        }
    }
    Ok(())
}

pub(super) fn check_attributes(attributes: &[Attribute], site: AttributeSite) -> syn::Result<()> {
    for attribute in attributes {
        let path = attribute.path();
        if path.is_ident("cfg") || path.is_ident("cfg_attr") {
            return Err(Error::new_spanned(
                attribute,
                "method does not support remaining cfg or cfg_attr attributes; gate the complete function or module before expansion",
            ));
        }
        if path.is_ident("expect") {
            return Err(Error::new_spanned(
                attribute,
                "method does not duplicate #[expect] attributes; qualify lint expectations separately",
            ));
        }
        let common = ["doc", "allow", "warn", "deny", "forbid"]
            .iter()
            .any(|name| path.is_ident(name));
        let callable = matches!(site, AttributeSite::Function)
            && ["must_use", "deprecated", "track_caller", "inline", "cold"]
                .iter()
                .any(|name| path.is_ident(name));
        if !common && !callable {
            return Err(Error::new_spanned(
                attribute,
                "unsupported method attribute; use documented documentation, lint, and function attributes",
            ));
        }
    }
    Ok(())
}

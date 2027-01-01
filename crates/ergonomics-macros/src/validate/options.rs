//! Parse function paths, the declared error, and one explicit method policy.

use std::collections::HashSet;

use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::{Attribute, DeriveInput, Error, Expr, ExprPath, Ident, Meta, Token, Type, Visibility};

pub(super) struct Options {
    pub(super) error: Type,
    pub(super) checks: Vec<ExprPath>,
    pub(super) name: Option<Ident>,
    pub(super) visibility: Option<Visibility>,
}

pub(super) fn container(input: &DeriveInput) -> syn::Result<Options> {
    let attribute = single(&input.attrs)?
        .ok_or_else(|| Error::new_spanned(&input.ident, "add #[validate(error = ErrorType)]"))?;
    if !matches!(attribute.meta, Meta::List(_)) {
        return Err(Error::new_spanned(
            attribute,
            "expected #[validate(error = ErrorType, check(path), name = method, vis = pub(crate))]",
        ));
    }
    let mut seen = HashSet::new();
    let mut error = None;
    let mut checks = Vec::new();
    let mut name = None;
    let mut visibility = None;
    attribute.parse_nested_meta(|meta| {
        let option = meta.path.get_ident().map(|name| name.unraw().to_string());
        let Some(option) = option.as_deref() else {
            return Err(meta.error("unknown Validate option; expected error, check, name, or vis"));
        };
        if !matches!(option, "error" | "check" | "name" | "vis") {
            return Err(meta.error("unknown Validate option; expected error, check, name, or vis"));
        }
        if !seen.insert(option.to_owned()) {
            return Err(meta.error(format!("duplicate Validate `{option}` option")));
        }
        match option {
            "error" => error = Some(meta.value()?.parse()?),
            "name" => name = Some(meta.value()?.parse()?),
            "vis" => {
                let selected: Visibility = meta.value()?.parse()?;
                if matches!(selected, Visibility::Inherited) {
                    return Err(meta.error(
                        "Validate vis requires native Rust visibility; use pub(self) for private",
                    ));
                }
                visibility = Some(selected);
            }
            "check" => {
                if !meta.input.peek(syn::token::Paren) {
                    return Err(meta.error("Validate check requires a parenthesized function list"));
                }
                let content;
                syn::parenthesized!(content in meta.input);
                checks = paths(Punctuated::<Expr, Token![,]>::parse_terminated(&content)?)?;
                if checks.is_empty() {
                    return Err(meta.error("Validate check requires at least one function path"));
                }
            }
            _ => unreachable!("Validate option"),
        }
        Ok(())
    })?;
    let error =
        error.ok_or_else(|| Error::new_spanned(attribute, "Validate requires error = Type"))?;
    Ok(Options {
        error,
        checks,
        name,
        visibility,
    })
}

pub(super) fn paths(expressions: Punctuated<Expr, Token![,]>) -> syn::Result<Vec<ExprPath>> {
    expressions
        .into_iter()
        .map(|expression| match expression {
            Expr::Path(path) => Ok(path),
            expression => Err(Error::new_spanned(
                expression,
                "Validate callbacks require function paths, not expressions",
            )),
        })
        .collect()
}

pub(super) fn single(attributes: &[Attribute]) -> syn::Result<Option<&Attribute>> {
    let mut selected = attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("validate"));
    let first = selected.next();
    if let Some(duplicate) = selected.next() {
        let mut error = Error::new_spanned(
            duplicate,
            "use one #[validate(...)] attribute per struct or selected field",
        );
        error.combine(Error::new_spanned(
            first.expect("first attribute"),
            "the first #[validate] is here",
        ));
        return Err(error);
    }
    Ok(first)
}

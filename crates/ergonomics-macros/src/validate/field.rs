//! Select either existing Result callbacks or one boolean predicate with its error.

use std::collections::HashSet;

use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::{Error, Expr, ExprPath, Field, Meta, Token};

use super::options;

pub(super) enum Checks {
    Callbacks(Vec<ExprPath>),
    Predicate {
        condition: Box<Expr>,
        error: Box<Expr>,
    },
}

pub(super) fn parse(field: &Field) -> syn::Result<Option<Checks>> {
    let Some(attribute) = options::single(&field.attrs)? else {
        return Ok(None);
    };
    if !matches!(attribute.meta, Meta::List(_)) {
        return Err(Error::new_spanned(
            attribute,
            "expected #[validate(path, ...)] or #[validate(predicate = rule, error = value)] on a selected field",
        ));
    }
    let expressions = attribute.parse_args_with(Punctuated::<Expr, Token![,]>::parse_terminated)?;
    if expressions.is_empty() {
        return Err(Error::new_spanned(
            attribute,
            "Validate field selection requires at least one function path",
        ));
    }
    if !expressions
        .iter()
        .any(|value| matches!(value, Expr::Assign(_)))
    {
        return options::paths(expressions).map(|paths| Some(Checks::Callbacks(paths)));
    }
    let mut seen = HashSet::new();
    let mut condition = None;
    let mut error = None;
    for expression in expressions {
        let Expr::Assign(option) = expression else {
            return Err(Error::new_spanned(
                expression,
                "Validate predicate options cannot be combined with callback lists",
            ));
        };
        let name = match option.left.as_ref() {
            Expr::Path(path) if path.qself.is_none() => path.path.get_ident(),
            _ => None,
        };
        let Some(name) = name.map(|name| name.unraw().to_string()) else {
            return Err(Error::new_spanned(
                option.left,
                "unknown Validate field option; expected predicate or error",
            ));
        };
        if !matches!(name.as_str(), "predicate" | "error") {
            return Err(Error::new_spanned(
                option.left,
                "unknown Validate field option; expected predicate or error",
            ));
        }
        if !seen.insert(name.clone()) {
            return Err(Error::new_spanned(
                option.left,
                format!("duplicate Validate field `{name}` option"),
            ));
        }
        if name == "predicate" {
            if !matches!(option.right.as_ref(), Expr::Closure(_) | Expr::Path(_)) {
                return Err(Error::new_spanned(
                    option.right,
                    "Validate predicate requires a closure or function path",
                ));
            }
            condition = Some(option.right);
        } else {
            error = Some(option.right);
        }
    }
    let condition = condition.ok_or_else(|| {
        Error::new_spanned(
            attribute,
            "Validate predicate selection requires predicate = rule",
        )
    })?;
    let error = error.ok_or_else(|| {
        Error::new_spanned(
            attribute,
            "Validate predicate selection requires error = value",
        )
    })?;
    Ok(Some(Checks::Predicate { condition, error }))
}

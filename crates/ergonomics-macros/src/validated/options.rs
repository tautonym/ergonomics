//! Parse explicit function lists and one declared validation error.

use std::collections::HashSet;

use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::{DeriveInput, Error, Expr, ExprPath, Meta, Token, Type};

use super::Options;

pub(super) fn parse(input: &DeriveInput) -> syn::Result<Options> {
    let mut attributes = input
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("validated"));
    let attribute = attributes.next().ok_or_else(|| {
        Error::new_spanned(
            &input.ident,
            "add #[validated(validate(check), error = ErrorType)]",
        )
    })?;
    if let Some(duplicate) = attributes.next() {
        let mut error =
            Error::new_spanned(duplicate, "use one #[validated(...)] attribute per struct");
        error.combine(Error::new_spanned(
            attribute,
            "the first #[validated] is here",
        ));
        return Err(error);
    }
    if !matches!(attribute.meta, Meta::List(_)) {
        return Err(Error::new_spanned(
            attribute,
            "expected #[validated(...)] with explicit validation functions",
        ));
    }
    let mut seen = HashSet::new();
    let mut normalize = Vec::new();
    let mut validate = Vec::new();
    let mut error: Option<Type> = None;
    let mut into = false;
    attribute.parse_nested_meta(|meta| {
        let option = meta.path.get_ident().map(|name| name.unraw().to_string());
        let Some(option) = option.as_deref() else {
            return Err(meta
                .error("unknown validated option; expected normalize, validate, error, or into"));
        };
        if !matches!(option, "normalize" | "validate" | "error" | "into") {
            return Err(meta
                .error("unknown validated option; expected normalize, validate, error, or into"));
        }
        if !seen.insert(option.to_owned()) {
            return Err(meta.error(format!("duplicate validated `{option}` option")));
        }
        match option {
            "normalize" => normalize = paths(&meta, option)?,
            "validate" => validate = paths(&meta, option)?,
            "error" => error = Some(meta.value()?.parse()?),
            "into" => {
                if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
                    return Err(meta.error("validated `into` does not take a value"));
                }
                into = true;
            }
            _ => unreachable!("validated option"),
        }
        Ok(())
    })?;
    if validate.is_empty() {
        return Err(Error::new_spanned(
            attribute,
            "validated requires validate(check) with at least one function",
        ));
    }
    let error =
        error.ok_or_else(|| Error::new_spanned(attribute, "validated requires error = Type"))?;
    Ok(Options {
        normalize,
        validate,
        error,
        into,
    })
}

fn paths(meta: &syn::meta::ParseNestedMeta<'_>, option: &str) -> syn::Result<Vec<ExprPath>> {
    if !meta.input.peek(syn::token::Paren) {
        return Err(meta.error(format!(
            "validated {option} requires a parenthesized function list"
        )));
    }
    let content;
    syn::parenthesized!(content in meta.input);
    let expressions = Punctuated::<Expr, Token![,]>::parse_terminated(&content)?;
    if expressions.is_empty() {
        return Err(meta.error(format!("validated {option} requires at least one function")));
    }
    expressions
        .into_iter()
        .map(|expression| match expression {
            Expr::Path(path) => Ok(path),
            expression => Err(Error::new_spanned(
                expression,
                format!("validated {option} requires function paths, not expressions"),
            )),
        })
        .collect()
}

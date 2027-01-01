//! Read explicit field policies without changing Builder's generated surface.

use super::*;

pub(crate) enum Policy {
    Trait,
    Expression(Expr),
}

pub(crate) fn policy(field: &Field) -> syn::Result<Option<Policy>> {
    Ok(match parse_field_options(field)?.default {
        Some(DefaultValue::Trait) => Some(Policy::Trait),
        Some(DefaultValue::Expression(expression)) => Some(Policy::Expression(expression)),
        None => None,
        Some(DefaultValue::Optional) => unreachable!("implicit Option policy is not parsed"),
    })
}

pub(crate) fn normalize(expression: &mut Expr, owner: Type) -> syn::Result<()> {
    let mut normalizer = NormalizeSelf::new(Some(owner));
    normalizer.visit_expr_mut(expression);
    normalizer.finish()
}

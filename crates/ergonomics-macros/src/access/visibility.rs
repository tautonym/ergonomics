//! Native Rust visibility overrides shared by getters and projections.

use syn::{meta::ParseNestedMeta, Error, Token, Visibility};

pub(super) fn parse(
    meta: &ParseNestedMeta<'_>,
    slot: &mut Option<Visibility>,
    helper: &str,
) -> syn::Result<()> {
    if slot.is_some() {
        return Err(meta.error(format!("duplicate {helper} `vis` option")));
    }
    let message =
        format!("{helper} `vis` requires Rust visibility syntax, such as `vis = pub(crate)`");
    if !meta.input.peek(Token![=]) {
        return Err(meta.error(&message));
    }
    let value = meta.value()?;
    // Visibility::parse also accepts an absent visibility. An explicit override
    // must contain `pub` or a Rust restriction; absence inherits the owner.
    if !value.peek(Token![pub]) {
        return Err(value.error(&message));
    }
    let visibility = value
        .parse::<Visibility>()
        .map_err(|error| Error::new(error.span(), &message))?;
    if !value.is_empty() && !value.peek(Token![,]) {
        return Err(value.error(&message));
    }
    *slot = Some(visibility);
    Ok(())
}

//! Validate opt-in mapping policy while keeping ordinary Patch selection intact.

use std::collections::HashMap;

use proc_macro2::Span;
use syn::visit_mut::VisitMut;
use syn::{Error, Type};

use super::super::{normalize::Normalize, FieldOptions, KeyParser};
use super::syntax;

pub(in crate::patch) fn normalize_error(
    error: &mut Option<Type>,
    normalizer: &mut Normalize,
) -> syn::Result<()> {
    if let Some(error) = error {
        syntax::error_type(error)?;
        normalizer.visit_type_mut(error);
    }
    Ok(())
}

pub(in crate::patch) fn field(
    options: &mut FieldOptions,
    enabled: bool,
    field_type: &Type,
    normalizer: &mut Normalize,
    keys: &mut HashMap<String, Span>,
) -> syn::Result<Option<KeyParser>> {
    let (Some(key), Some(mut parse)) = (options.key.take(), options.parse.take()) else {
        return Ok(None);
    };
    if !enabled {
        return Err(Error::new_spanned(
            key,
            "Patch keyed fields require #[patch(lookup(error = ErrorType))] on the owner",
        ));
    }
    if key.value().is_empty() {
        return Err(Error::new_spanned(
            key,
            "Patch lookup keys must not be empty",
        ));
    }
    if let Some(previous) = keys.insert(key.value(), key.span()) {
        let mut error = Error::new_spanned(&key, "Patch lookup keys must be unique");
        error.combine(Error::new(
            previous,
            "the previous mapping for this key is here",
        ));
        return Err(error);
    }
    syntax::field_type(field_type)?;
    syntax::parser(&parse)?;
    normalizer.visit_expr_path_mut(&mut parse);
    Ok(Some(KeyParser { key, parse }))
}

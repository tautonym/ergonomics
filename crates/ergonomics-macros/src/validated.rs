//! Ordered normalization and checked construction for private-field values.

use proc_macro2::TokenStream;
use syn::{DeriveInput, ExprPath, Field, Generics, Ident, Type};

mod construction;
mod normalize;
mod options;
mod rejection;
mod validation;

struct Options {
    normalize: Vec<ExprPath>,
    validate: Vec<ExprPath>,
    error: Type,
    into: bool,
}

struct Model {
    input: DeriveInput,
    field: Field,
    options: Options,
    target: Type,
    rejection: Ident,
    rejection_generics: Generics,
    rejection_field: Type,
    error_parameter: Ident,
    value: Ident,
    failure: Ident,
    formatter: Ident,
}

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    let model = validation::model(input)?;
    let construction = construction::expand(&model);
    let rejection = rejection::expand(&model);
    Ok(quote::quote!(#construction #rejection))
}

#[cfg(test)]
#[path = "validated_tests.rs"]
mod tests;

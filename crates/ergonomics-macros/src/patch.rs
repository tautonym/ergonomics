//! Typed, selected replacements with an explicit owned validation boundary.

use proc_macro2::{Span, TokenStream};
use syn::{DeriveInput, ExprPath, Field, Generics, Ident, LitStr, Type};

mod application;
mod emission;
mod lookup;
mod normalize;
mod options;
mod rejection;
mod setters;
mod validation;

#[derive(Default)]
struct Options {
    name: Option<Ident>,
    validate: Option<ExprPath>,
    error: Option<Type>,
    lookup: Option<Type>,
    pair: bool,
}

#[derive(Default)]
struct FieldOptions {
    name: Option<Ident>,
    into: Option<Span>,
    key: Option<LitStr>,
    parse: Option<ExprPath>,
}

struct KeyParser {
    key: LitStr,
    parse: ExprPath,
}

struct SelectedField {
    field: Field,
    slot: Ident,
    method: Ident,
    optional: Option<Type>,
    into: bool,
    lookup: Option<KeyParser>,
}

struct Model {
    input: DeriveInput,
    options: Options,
    name: Ident,
    error_name: Ident,
    target: Type,
    generics: Generics,
    fields: Vec<SelectedField>,
    binding: Ident,
    owner: Ident,
    error: Ident,
    error_parameter: Ident,
}

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    let model = validation::model(input)?;
    emission::expand(&model)
}

#[cfg(test)]
#[path = "patch_tests.rs"]
mod tests;

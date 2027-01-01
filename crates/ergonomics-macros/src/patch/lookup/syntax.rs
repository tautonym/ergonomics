//! Keep new relocated lookup declarations visible to owner-Self normalization.

use proc_macro2::TokenStream;
use syn::visit_mut::VisitMut;
use syn::{Attribute, Error, ExprPath, Macro, Type};

pub(super) fn error_type(ty: &Type) -> syn::Result<()> {
    let mut guard = Guard::default();
    guard.visit_type_mut(&mut ty.clone());
    guard.finish()
}

pub(super) fn field_type(ty: &Type) -> syn::Result<()> {
    error_type(ty)
}

pub(super) fn parser(path: &ExprPath) -> syn::Result<()> {
    let mut guard = Guard::default();
    guard.visit_expr_path_mut(&mut path.clone());
    guard.finish()
}

#[derive(Default)]
struct Guard {
    error: Option<Error>,
}

impl Guard {
    fn finish(self) -> syn::Result<()> {
        self.error.map_or(Ok(()), Err)
    }

    fn reject(&mut self, value: impl quote::ToTokens, description: &str) {
        let error = Error::new_spanned(
            value,
            format!(
                "Patch lookup declarations do not support {description}; use a named type or function"
            ),
        );
        if let Some(previous) = &mut self.error {
            previous.combine(error);
        } else {
            self.error = Some(error);
        }
    }
}

impl VisitMut for Guard {
    fn visit_attribute_mut(&mut self, attribute: &mut Attribute) {
        self.reject(attribute, "attributes inside relocated syntax");
    }

    fn visit_macro_mut(&mut self, mac: &mut Macro) {
        self.reject(mac, "opaque macro input");
    }

    fn visit_token_stream_mut(&mut self, tokens: &mut TokenStream) {
        if !tokens.is_empty() {
            self.reject(tokens, "opaque syntax");
        }
    }
}

//! Keep authored summary paths explicit without interpreting nested opaque tokens.

use proc_macro2::TokenStream;
use syn::visit_mut::VisitMut;
use syn::{Attribute, Error, ExprPath, Macro};

pub(super) fn validate(path: &ExprPath) -> syn::Result<()> {
    let mut guard = Guard::default();
    guard.visit_expr_path_mut(&mut path.clone());
    guard.error.map_or(Ok(()), Err)
}

#[derive(Default)]
struct Guard {
    error: Option<Error>,
}

impl Guard {
    fn reject(&mut self, value: impl quote::ToTokens, description: &str) {
        let error = Error::new_spanned(
            value,
            format!(
                "Debug summary paths do not support {description}; use a named function or type"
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
        self.reject(attribute, "attributes inside the callback path");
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

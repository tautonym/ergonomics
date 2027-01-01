//! The shared policy must not hide which Self or receiver an expression uses.

use syn::visit_mut::{self, VisitMut};
use syn::{Attribute, Error, Expr, ExprPath, Item, Macro, Type};

pub(super) fn field_type(ty: &Type) -> syn::Result<()> {
    let mut guard = ExplicitSyntax::new("field types");
    guard.visit_type_mut(&mut ty.clone());
    guard.finish()
}

pub(super) fn expression(expression: &Expr) -> syn::Result<()> {
    let mut guard = ExplicitSyntax::new("expressions");
    guard.visit_expr_mut(&mut expression.clone());
    guard.finish()?;
    let mut receiver = FreeReceiver::default();
    receiver.visit_expr_mut(&mut expression.clone());
    receiver.0.map_or(Ok(()), Err)
}

struct ExplicitSyntax {
    subject: &'static str,
    error: Option<Error>,
}

impl ExplicitSyntax {
    fn new(subject: &'static str) -> Self {
        Self {
            subject,
            error: None,
        }
    }

    fn reject(&mut self, tokens: impl quote::ToTokens, kind: &str) {
        if self.error.is_none() {
            self.error = Some(Error::new_spanned(
                tokens,
                format!(
                    "shared builder defaults do not support {kind} in {}; use an explicit type, type alias, or factory function",
                    self.subject,
                ),
            ));
        }
    }

    fn finish(self) -> syn::Result<()> {
        self.error.map_or(Ok(()), Err)
    }
}

impl VisitMut for ExplicitSyntax {
    fn visit_macro_mut(&mut self, mac: &mut Macro) {
        self.reject(mac, "macros");
    }

    fn visit_attribute_mut(&mut self, attribute: &mut Attribute) {
        self.reject(attribute, "attributes");
    }

    fn visit_token_stream_mut(&mut self, tokens: &mut proc_macro2::TokenStream) {
        // This covers every opaque expression, type, pattern, and local item.
        // Empty statements also use Verbatim and contain nothing to inspect.
        if !tokens.is_empty() {
            self.reject(tokens, "opaque syntax");
        }
    }
}

#[derive(Default)]
struct FreeReceiver(Option<Error>);

impl VisitMut for FreeReceiver {
    fn visit_item_mut(&mut self, _item: &mut Item) {
        // A nested item has its own receiver and Self scope, just as it does
        // in Builder's existing normalizer. Other guards still inspect it.
    }

    fn visit_expr_path_mut(&mut self, expression: &mut ExprPath) {
        if expression.qself.is_none()
            && expression.path.leading_colon.is_none()
            && expression.path.segments.len() == 1
            && expression.path.is_ident("self")
            && self.0.is_none()
        {
            self.0 = Some(Error::new_spanned(
                &*expression,
                "shared builder defaults cannot refer to the Builder receiver self; use a factory function",
            ));
        }
        visit_mut::visit_expr_path_mut(self, expression);
    }
}

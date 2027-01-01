//! Defaults belong to a call's inputs and do not borrow the hidden receiver.

use proc_macro2::{TokenStream, TokenTree};
use syn::punctuated::Punctuated;
use syn::visit_mut::VisitMut;
use syn::{Attribute, Error, Meta, Token};

pub(super) fn check(attributes: &[Attribute]) -> syn::Result<()> {
    for attribute in attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("builder"))
    {
        for meta in attribute.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)? {
            if let Meta::NameValue(mut value) = meta {
                if value.path.is_ident("default") {
                    let mut visitor = ReceiverUse(None);
                    visitor.visit_expr_mut(&mut value.value);
                    if let Some(error) = visitor.0 {
                        return Err(error);
                    }
                }
            }
        }
    }
    Ok(())
}

struct ReceiverUse(Option<Error>);

impl ReceiverUse {
    fn reject(&mut self, tokens: impl quote::ToTokens) {
        if self.0.is_none() {
            self.0 = Some(Error::new_spanned(tokens,
                "method builder defaults cannot access self; use an explicit input or authored method logic"));
        }
    }
}

impl VisitMut for ReceiverUse {
    fn visit_item_mut(&mut self, _: &mut syn::Item) {}

    fn visit_expr_path_mut(&mut self, value: &mut syn::ExprPath) {
        if value.qself.is_none() && value.path.is_ident("self") {
            self.reject(&*value);
        }
        syn::visit_mut::visit_expr_path_mut(self, value);
    }

    fn visit_macro_mut(&mut self, value: &mut syn::Macro) {
        if contains_receiver(value.tokens.clone()) {
            self.reject(value);
        }
    }
}

fn contains_receiver(tokens: TokenStream) -> bool {
    tokens.into_iter().any(|token| match token {
        TokenTree::Ident(ident) => ident == "self",
        TokenTree::Group(group) => contains_receiver(group.stream()),
        _ => false,
    })
}

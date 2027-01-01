//! A consuming self parameter cannot infer an output lifetime from its owner.

use syn::visit_mut::{self, VisitMut};
use syn::{Error, ReturnType};

pub(super) fn explicit_lifetimes(output: &ReturnType) -> syn::Result<()> {
    let mut check = Output { error: None };
    check.visit_return_type_mut(&mut output.clone());
    match check.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

struct Output {
    error: Option<Error>,
}

impl Output {
    fn reject(&mut self, tokens: impl quote::ToTokens) {
        if self.error.is_none() {
            self.error = Some(Error::new_spanned(tokens,
                "consuming methods on lifetime-bearing generic owners require explicit output lifetimes; name the borrowed lifetime instead of eliding it"));
        }
    }
}

impl VisitMut for Output {
    fn visit_type_reference_mut(&mut self, value: &mut syn::TypeReference) {
        if value.lifetime.is_none() {
            self.reject(&*value);
        }
        visit_mut::visit_type_reference_mut(self, value);
    }

    fn visit_lifetime_mut(&mut self, value: &mut syn::Lifetime) {
        if value.ident == "_" {
            self.reject(value);
        }
    }

    fn visit_type_bare_fn_mut(&mut self, _: &mut syn::TypeBareFn) {}
    fn visit_parenthesized_generic_arguments_mut(
        &mut self,
        _: &mut syn::ParenthesizedGenericArguments,
    ) {
    }
}

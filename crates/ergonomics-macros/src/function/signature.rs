use super::*;
use crate::builder::opaque::{Callable, InputType};

#[derive(Clone, Copy)]
pub(super) enum Position {
    Input,
    Output,
}

pub(super) struct SignatureTypeCheck {
    position: Position,
    error: Option<Error>,
    callable_depth: usize,
    opaque: InputType,
}

impl SignatureTypeCheck {
    pub(super) fn check(ty: &mut Type, position: Position) -> syn::Result<()> {
        let mut check = Self {
            position,
            error: None,
            callable_depth: 0,
            opaque: InputType::new(Callable::Function, matches!(ty, Type::ImplTrait(_))),
        };
        check.visit_type_mut(ty);
        match check.error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn report(&mut self, tokens: impl quote::ToTokens, message: &str) {
        let error = Error::new_spanned(tokens, message);
        if let Some(existing) = &mut self.error {
            existing.combine(error);
        } else {
            self.error = Some(error);
        }
    }

    fn lifetime_message(&self) -> &'static str {
        match self.position {
            Position::Input => "function builder inputs require explicit named lifetimes; use &'a T or &'static T",
            Position::Output => "function builder outputs require explicit named lifetimes; write the return lifetime explicitly",
        }
    }
}

impl VisitMut for SignatureTypeCheck {
    fn visit_type_reference_mut(&mut self, reference: &mut syn::TypeReference) {
        if self.callable_depth == 0 && reference.lifetime.is_none() {
            self.report(&*reference, self.lifetime_message());
        }
        visit_mut::visit_type_reference_mut(self, reference);
    }

    fn visit_lifetime_mut(&mut self, lifetime: &mut syn::Lifetime) {
        if self.callable_depth == 0 && lifetime.ident == "_" {
            self.report(&*lifetime, self.lifetime_message());
        }
    }

    fn visit_type_bare_fn_mut(&mut self, function: &mut syn::TypeBareFn) {
        // Elision inside a function-pointer signature is locally quantified.
        // Copying the complete signature retains its original relationships.
        self.callable_depth += 1;
        visit_mut::visit_type_bare_fn_mut(self, function);
        self.callable_depth -= 1;
    }

    fn visit_parenthesized_generic_arguments_mut(
        &mut self,
        arguments: &mut syn::ParenthesizedGenericArguments,
    ) {
        // Fn/FnMut/FnOnce arguments have the same local elision scope.
        self.callable_depth += 1;
        visit_mut::visit_parenthesized_generic_arguments_mut(self, arguments);
        self.callable_depth -= 1;
    }

    fn visit_type_impl_trait_mut(&mut self, opaque: &mut syn::TypeImplTrait) {
        if matches!(self.position, Position::Input) {
            if let Some(message) = self.opaque.enter() {
                self.report(&*opaque, &message);
            }
        }
        visit_mut::visit_type_impl_trait_mut(self, opaque);
        if matches!(self.position, Position::Input) {
            self.opaque.leave();
        }
    }

    fn visit_type_infer_mut(&mut self, placeholder: &mut syn::TypeInfer) {
        self.report(
            placeholder,
            "function builder signatures require explicit types; replace _ with a named type",
        );
    }

    fn visit_type_macro_mut(&mut self, mac: &mut syn::TypeMacro) {
        self.report(
            mac,
            "function builder signatures do not support type macros; use a named type",
        );
    }

    fn visit_type_param_bound_mut(&mut self, bound: &mut TypeParamBound) {
        if let Some(message) = self.opaque.bound(bound) {
            self.report(&*bound, &message);
        } else if matches!(bound, TypeParamBound::PreciseCapture(_)) {
            self.report(
                &*bound,
                "function builders do not yet support precise-capture use<...> return bounds",
            );
        }
        visit_mut::visit_type_param_bound_mut(self, bound);
    }
}

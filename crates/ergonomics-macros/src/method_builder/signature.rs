//! Stored types are explicit; output elision can use a retained receiver borrow.

use crate::builder::opaque::{Callable, InputType};
use syn::visit_mut::{self, VisitMut};
use syn::{Error, Generics, Lifetime, Type, TypeParamBound};

#[derive(Clone, Copy)]
pub(super) enum Position {
    Owner,
    Input,
    Output,
}

pub(super) struct Types {
    position: Position,
    receiver: Option<Lifetime>,
    callable_depth: usize,
    opaque: InputType,
    error: Option<Error>,
}

impl Types {
    pub(super) fn check(
        ty: &mut Type,
        position: Position,
        receiver: Option<Lifetime>,
    ) -> syn::Result<()> {
        let mut visitor = Self {
            position,
            receiver,
            callable_depth: 0,
            opaque: InputType::new(
                Callable::Method,
                matches!(position, Position::Input) && matches!(ty, Type::ImplTrait(_)),
            ),
            error: None,
        };
        visitor.visit_type_mut(ty);
        visitor.finish()
    }

    pub(super) fn generics(generics: &Generics) -> syn::Result<()> {
        let mut visitor = Self {
            position: Position::Input,
            receiver: None,
            callable_depth: 0,
            opaque: InputType::new(Callable::Method, false),
            error: None,
        };
        visitor.visit_generics_mut(&mut generics.clone());
        visitor.finish()
    }

    fn finish(self) -> syn::Result<()> {
        self.error.map_or(Ok(()), Err)
    }

    fn reject(&mut self, tokens: impl quote::ToTokens, message: &str) {
        let error = Error::new_spanned(tokens, message);
        if let Some(existing) = &mut self.error {
            existing.combine(error);
        } else {
            self.error = Some(error);
        }
    }

    fn lifetime_message(&self) -> &'static str {
        match self.position {
            Position::Owner => "method builder owners require explicit named lifetimes",
            Position::Input => {
                "method builder inputs require explicit named lifetimes; use &'a T or &'static T"
            }
            Position::Output => "consuming method builder outputs require explicit named lifetimes",
        }
    }

    fn output_lifetime(&self) -> Option<Lifetime> {
        if matches!(self.position, Position::Output) {
            self.receiver.clone()
        } else {
            None
        }
    }
}

impl VisitMut for Types {
    fn visit_type_reference_mut(&mut self, value: &mut syn::TypeReference) {
        if self.callable_depth == 0 && value.lifetime.is_none() {
            if let Some(lifetime) = self.output_lifetime() {
                value.lifetime = Some(lifetime);
            } else {
                self.reject(&*value, self.lifetime_message());
            }
        }
        visit_mut::visit_type_reference_mut(self, value);
    }

    fn visit_lifetime_mut(&mut self, value: &mut Lifetime) {
        if self.callable_depth == 0 && value.ident == "_" {
            if let Some(lifetime) = self.output_lifetime() {
                *value = lifetime;
            } else {
                self.reject(&*value, self.lifetime_message());
            }
        }
    }

    fn visit_type_bare_fn_mut(&mut self, value: &mut syn::TypeBareFn) {
        self.callable_depth += 1;
        visit_mut::visit_type_bare_fn_mut(self, value);
        self.callable_depth -= 1;
    }

    fn visit_parenthesized_generic_arguments_mut(
        &mut self,
        value: &mut syn::ParenthesizedGenericArguments,
    ) {
        self.callable_depth += 1;
        visit_mut::visit_parenthesized_generic_arguments_mut(self, value);
        self.callable_depth -= 1;
    }

    fn visit_type_impl_trait_mut(&mut self, value: &mut syn::TypeImplTrait) {
        if !matches!(self.position, Position::Output) {
            if let Some(message) = self.opaque.enter() {
                self.reject(&*value, &message);
            }
        }
        visit_mut::visit_type_impl_trait_mut(self, value);
        if !matches!(self.position, Position::Output) {
            self.opaque.leave();
        }
    }

    fn visit_type_infer_mut(&mut self, value: &mut syn::TypeInfer) {
        self.reject(
            value,
            "method builder signatures require explicit types; replace _ with a named type",
        );
    }

    fn visit_type_macro_mut(&mut self, value: &mut syn::TypeMacro) {
        self.reject(
            value,
            "method builder signatures do not support type macros; use a named type",
        );
    }

    fn visit_type_param_bound_mut(&mut self, value: &mut TypeParamBound) {
        let message = matches!(self.position, Position::Input)
            .then(|| self.opaque.bound(value))
            .flatten();
        if let Some(message) = message {
            self.reject(&*value, &message);
        } else if matches!(value, TypeParamBound::PreciseCapture(_)) {
            self.reject(
                &*value,
                "method builders do not support precise-capture use<...> return bounds",
            );
        }
        visit_mut::visit_type_param_bound_mut(self, value);
    }
}

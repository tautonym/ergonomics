use super::*;
use crate::builder::opaque::{Callable, InputType};

pub(super) fn supported_output(ty: &Type, target: &Type) -> bool {
    // Paths may be aliases with any spelling, arguments, or associated-type
    // projection. Rust verifies the actual Result and its success owner in the
    // finalizer; a procedural macro cannot resolve the alias declaration.
    is_target(ty, target) || matches!(ty, Type::Path(_))
}

pub(super) fn is_target(ty: &Type, target: &Type) -> bool {
    if matches!(ty,
        Type::Path(path)
        if path.qself.is_none() && path.path.is_ident("Self")
    ) {
        return true;
    }
    // The optional turbofish marker does not change a type's identity. Keep
    // all names, qualifications, and actual arguments otherwise exact; this
    // syntactic frontend deliberately does not attempt alias resolution.
    struct NormalizeTurbofish;
    impl VisitMut for NormalizeTurbofish {
        fn visit_angle_bracketed_generic_arguments_mut(
            &mut self,
            arguments: &mut syn::AngleBracketedGenericArguments,
        ) {
            arguments.colon2_token = None;
            visit_mut::visit_angle_bracketed_generic_arguments_mut(self, arguments);
        }
    }
    let mut written = ty.clone();
    let mut owner = target.clone();
    NormalizeTurbofish.visit_type_mut(&mut written);
    NormalizeTurbofish.visit_type_mut(&mut owner);
    written == owner
}

#[derive(Clone, Copy)]
pub(super) enum Position {
    Input,
    Output,
    Owner,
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
            opaque: InputType::new(Callable::Constructor, matches!(ty, Type::ImplTrait(_))),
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
            Position::Input => "constructor builder inputs require explicit named lifetimes; use &'a T or &'static T",
            Position::Output => "constructor builder outputs require explicit named lifetimes; write the return lifetime explicitly",
            Position::Owner => "constructor builder owners require explicit named lifetimes; declare the lifetime on the impl",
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
        self.callable_depth += 1;
        visit_mut::visit_type_bare_fn_mut(self, function);
        self.callable_depth -= 1;
    }

    fn visit_parenthesized_generic_arguments_mut(
        &mut self,
        arguments: &mut syn::ParenthesizedGenericArguments,
    ) {
        self.callable_depth += 1;
        visit_mut::visit_parenthesized_generic_arguments_mut(self, arguments);
        self.callable_depth -= 1;
    }

    fn visit_type_impl_trait_mut(&mut self, opaque: &mut syn::TypeImplTrait) {
        if matches!(self.position, Position::Owner) {
            self.report(
                &*opaque,
                "constructor builder owners do not support impl Trait; use an impl-level named generic parameter",
            );
        } else if matches!(self.position, Position::Input) {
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
            "constructor builder signatures require explicit types; replace _ with a named type",
        );
    }

    fn visit_type_macro_mut(&mut self, mac: &mut syn::TypeMacro) {
        self.report(
            mac,
            "constructor builder signatures do not support type macros; use a named type",
        );
    }

    fn visit_type_param_bound_mut(&mut self, bound: &mut TypeParamBound) {
        if let Some(message) = self.opaque.bound(bound) {
            self.report(&*bound, &message);
        } else if matches!(bound, TypeParamBound::PreciseCapture(_)) {
            self.report(
                &*bound,
                "constructor builders do not yet support precise-capture use<...> return bounds",
            );
        }
        visit_mut::visit_type_param_bound_mut(self, bound);
    }
}

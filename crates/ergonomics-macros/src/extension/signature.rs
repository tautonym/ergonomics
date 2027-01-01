//! Check visible signature types without rewriting Self, lifetimes, or predicates.

use syn::visit_mut::{self, VisitMut};
use syn::{Error, Generics, Type};

pub(super) struct Types {
    allow_opaque: bool,
    owner: bool,
    output: bool,
    error: Option<Error>,
}

impl Types {
    pub(super) fn owner(ty: &Type) -> syn::Result<()> {
        Self::ty(ty, false, true)
    }

    pub(super) fn input(ty: &Type) -> syn::Result<()> {
        Self::ty(ty, true, false)
    }

    pub(super) fn output(ty: &Type) -> syn::Result<()> {
        let mut check = Self::new(true, false);
        check.output = true;
        check.visit_type_mut(&mut ty.clone());
        check.finish()
    }

    pub(super) fn generics(generics: &Generics) -> syn::Result<()> {
        let mut check = Self::new(false, false);
        check.visit_generics_mut(&mut generics.clone());
        check.finish()
    }

    fn ty(ty: &Type, allow_opaque: bool, owner: bool) -> syn::Result<()> {
        let mut check = Self::new(allow_opaque, owner);
        check.visit_type_mut(&mut ty.clone());
        check.finish()
    }

    fn new(allow_opaque: bool, owner: bool) -> Self {
        Self {
            allow_opaque,
            owner,
            output: false,
            error: None,
        }
    }

    fn report(&mut self, tokens: impl quote::ToTokens, message: &str) {
        let error = Error::new_spanned(tokens, message);
        match &mut self.error {
            Some(previous) => previous.combine(error),
            None => self.error = Some(error),
        }
    }

    fn finish(self) -> syn::Result<()> {
        match self.error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

impl VisitMut for Types {
    fn visit_type_impl_trait_mut(&mut self, opaque: &mut syn::TypeImplTrait) {
        if !self.allow_opaque {
            self.report(
                &*opaque,
                "extension requires explicit owner and bound types; impl Trait is supported in method inputs and outputs",
            );
        }
        visit_mut::visit_type_impl_trait_mut(self, opaque);
    }

    fn visit_precise_capture_mut(&mut self, capture: &mut syn::PreciseCapture) {
        if self.output {
            self.report(
                &*capture,
                "extension outputs do not support precise capture bounds (use<...>); use ordinary opaque bounds or an explicit return type",
            );
        }
        visit_mut::visit_precise_capture_mut(self, capture);
    }

    fn visit_type_infer_mut(&mut self, placeholder: &mut syn::TypeInfer) {
        self.report(
            placeholder,
            "extension signatures require explicit types; replace _ with a named type",
        );
    }

    fn visit_type_macro_mut(&mut self, mac: &mut syn::TypeMacro) {
        self.report(mac, "extension signatures do not support type macros");
    }

    fn visit_type_path_mut(&mut self, path: &mut syn::TypePath) {
        if self.owner
            && path.qself.is_none()
            && path
                .path
                .segments
                .first()
                .is_some_and(|part| part.ident == "Self")
        {
            self.report(
                &*path,
                "extension owner cannot refer to Self; name the implementation target",
            );
        }
        visit_mut::visit_type_path_mut(self, path);
    }
}

//! Preserve authored opaque bounds while validating visible signature types.

use syn::visit_mut::{self, VisitMut};
use syn::{Error, Generics, Type};

pub(super) struct SignatureTypes {
    output: bool,
    error: Option<Error>,
}

impl SignatureTypes {
    pub(super) fn input(ty: &mut Type) -> syn::Result<()> {
        let mut check = Self::new(false);
        check.visit_type_mut(ty);
        check.finish()
    }

    pub(super) fn output(ty: &mut Type) -> syn::Result<()> {
        let mut check = Self::new(true);
        check.visit_type_mut(ty);
        check.finish()
    }

    pub(super) fn generics(generics: &mut Generics) -> syn::Result<()> {
        let mut check = Self::new(false);
        check.visit_generics_mut(generics);
        check.finish()
    }

    fn new(output: bool) -> Self {
        Self {
            output,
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

impl VisitMut for SignatureTypes {
    fn visit_precise_capture_mut(&mut self, capture: &mut syn::PreciseCapture) {
        if self.output {
            self.report(
                &*capture,
                "method outputs do not support precise capture bounds (use<...>); use ordinary opaque bounds or an explicit return type",
            );
        }
        visit_mut::visit_precise_capture_mut(self, capture);
    }

    fn visit_type_infer_mut(&mut self, placeholder: &mut syn::TypeInfer) {
        self.report(
            placeholder,
            "method signatures require explicit types; replace _ with a named type",
        );
    }

    fn visit_type_macro_mut(&mut self, mac: &mut syn::TypeMacro) {
        self.report(mac, "method signatures do not support type macros");
    }
}

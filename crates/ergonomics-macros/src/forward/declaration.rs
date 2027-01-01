//! Preserve ordinary signatures while validating the selected field-read form.

use syn::parse::{Parse, ParseStream};
use syn::visit_mut::{self, VisitMut};
use syn::{Attribute, Error, FnArg, Member, ReturnType, Signature, Token, Type, Visibility};

use super::options::{FieldAlias, Mode};

pub(super) struct Declaration {
    pub attrs: Vec<Attribute>,
    pub visibility: Visibility,
    pub signature: Signature,
}

pub(super) struct Selected {
    pub declaration: Declaration,
    pub field: Member,
    pub by_value: bool,
}

impl Parse for Declaration {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let visibility = input.parse()?;
        let signature = input.parse()?;
        input.parse::<Token![;]>()?;
        Ok(Self {
            attrs,
            visibility,
            signature,
        })
    }
}

impl Declaration {
    pub(super) fn check(mut self, mode: Mode) -> syn::Result<Selected> {
        super::reject_conditional(&self.attrs)?;
        let mut field = None;
        for attribute in &self.attrs {
            if !attribute.path().is_ident("forward") {
                continue;
            }
            if field.is_some() {
                return Err(Error::new_spanned(
                    attribute,
                    "use one #[forward(field = member)] helper per method",
                ));
            }
            field = Some(attribute.parse_args::<FieldAlias>()?.0);
        }
        self.attrs
            .retain(|attribute| !attribute.path().is_ident("forward"));

        let signature = &self.signature;
        if signature.asyncness.is_some()
            || signature.unsafety.is_some()
            || signature.abi.is_some()
            || signature.variadic.is_some()
        {
            return Err(Error::new_spanned(
                signature,
                "field forwarding supports safe synchronous Rust methods, optionally const; async, unsafe, extern, and variadic methods are unsupported",
            ));
        }
        if signature.inputs.len() != 1 {
            return Err(Error::new_spanned(
                &signature.inputs,
                "field forwarding requires exactly one self receiver and no other arguments",
            ));
        }
        let Some(FnArg::Receiver(receiver)) = signature.inputs.first() else {
            return Err(Error::new_spanned(
                &signature.inputs,
                "field forwarding requires a self receiver",
            ));
        };
        if receiver.colon_token.is_some() || receiver.mutability.is_some() {
            return Err(Error::new_spanned(receiver, "field forwarding supports only `&self` or `self`; typed and mutable receivers are unsupported"));
        }
        super::reject_conditional(&receiver.attrs)?;
        let by_value = receiver.reference.is_none();
        let ReturnType::Type(_, output) = &signature.output else {
            return Err(Error::new_spanned(
                signature,
                "field forwarding requires an explicit return type",
            ));
        };
        let mut check = OutputTypeCheck(None);
        check.visit_type_mut(&mut output.as_ref().clone());
        if let Some(error) = check.0 {
            return Err(error);
        }
        let output = unwrapped(output);
        if mode == Mode::Borrow {
            if by_value {
                return Err(Error::new_spanned(
                    receiver,
                    "borrow forwarding requires an `&self` receiver",
                ));
            }
            if !matches!(output, Type::Reference(reference) if reference.mutability.is_none()) {
                return Err(Error::new_spanned(
                    output,
                    "borrow forwarding requires an explicit shared-reference return type",
                ));
            }
        }
        let field = field.unwrap_or_else(|| Member::Named(signature.ident.clone()));
        Ok(Selected {
            declaration: self,
            field,
            by_value,
        })
    }
}

struct OutputTypeCheck(Option<Error>);

impl VisitMut for OutputTypeCheck {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if self.0.is_some() {
            return;
        }
        let message = match ty {
            Type::ImplTrait(_) => {
                Some("field forwarding does not support opaque `impl Trait` return types")
            }
            Type::Infer(_) => Some("field forwarding does not support inferred `_` return types"),
            _ => None,
        };
        if let Some(message) = message {
            self.0 = Some(Error::new_spanned(ty, message));
        } else {
            visit_mut::visit_type_mut(self, ty);
        }
    }
}

fn unwrapped(mut ty: &Type) -> &Type {
    loop {
        ty = match ty {
            Type::Paren(paren) => &paren.elem,
            Type::Group(group) => &group.elem,
            _ => return ty,
        };
    }
}

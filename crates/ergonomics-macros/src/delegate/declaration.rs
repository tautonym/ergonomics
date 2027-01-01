//! Validate forwarding syntax while retaining the wrapper's Rust signature.

use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::{parse_quote, Attribute, Error, Expr, FnArg, Ident, Pat, Signature, Token, Visibility};

use super::attributes::{self, Site};
use super::options::{MethodOptions, Target};
use super::receiver::{self, Projection};

pub(super) struct Declaration {
    pub attrs: Vec<Attribute>,
    pub visibility: Visibility,
    pub signature: Signature,
}

pub(super) struct Selected {
    pub declaration: Declaration,
    pub method: Ident,
    pub arguments: Vec<Expr>,
    pub projection: Option<Projection>,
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
    pub(super) fn check(mut self, target: &Target) -> syn::Result<Selected> {
        let mut options = None;
        for attribute in &self.attrs {
            if !attribute.path().is_ident("delegate") {
                continue;
            }
            if options.is_some() {
                return Err(Error::new_spanned(
                    attribute,
                    "use one #[delegate(...)] helper per method",
                ));
            }
            options = Some(attribute.parse_args::<MethodOptions>()?);
        }
        let MethodOptions {
            method,
            project,
            arguments: mapped,
        } = options.unwrap_or_default();
        self.attrs
            .retain(|attribute| !attribute.path().is_ident("delegate"));
        attributes::check(&self.attrs, Site::Method)?;
        let signature = &mut self.signature;
        if signature.unsafety.is_some() || signature.abi.is_some() || signature.variadic.is_some() {
            return Err(Error::new_spanned(
                signature,
                "delegate supports safe Rust methods; unsafe, extern, and variadic declarations are unsupported",
            ));
        }
        if signature.asyncness.is_some() && signature.constness.is_some() {
            return Err(Error::new_spanned(
                signature,
                "delegate does not support const async methods",
            ));
        }
        if signature.asyncness.is_some() {
            if let Some(attribute) = self
                .attrs
                .iter()
                .find(|attr| attr.path().is_ident("track_caller"))
            {
                return Err(Error::new_spanned(
                    attribute,
                    "delegate does not support track_caller on async methods; caller tracking is ineffective for native async functions",
                ));
            }
        }
        attributes::check_generics(&signature.generics)?;
        let Some(FnArg::Receiver(receiver)) = signature.inputs.first_mut() else {
            return Err(Error::new_spanned(
                signature,
                "delegate requires a self receiver",
            ));
        };
        attributes::check(&receiver.attrs, Site::Parameter)?;
        let projection = receiver::check(receiver, project, mapped.is_some())?;
        let mut arguments = Vec::new();
        for argument in signature.inputs.iter_mut().skip(1) {
            let FnArg::Typed(argument) = argument else {
                return Err(Error::new_spanned(
                    argument,
                    "delegate requires exactly one first-position self receiver",
                ));
            };
            attributes::check(&argument.attrs, Site::Parameter)?;
            let Pat::Ident(binding) = argument.pat.as_mut() else {
                return Err(Error::new_spanned(
                    &argument.pat,
                    "delegate arguments require simple named bindings; destructuring and wildcard patterns are unsupported",
                ));
            };
            attributes::check(&binding.attrs, Site::Parameter)?;
            if binding.by_ref.is_some() || binding.subpat.is_some() {
                return Err(Error::new_spanned(
                    binding,
                    "delegate arguments require simple named bindings; ref and subpatterns are unsupported",
                ));
            }
            if mapped.is_none() {
                binding.mutability = None;
            }
            let name = &binding.ident;
            arguments.push(parse_quote!(#name));
        }
        let method = method.unwrap_or_else(|| signature.ident.clone());
        if matches!(target, Target::Owner)
            && projection.is_none()
            && method.unraw() == signature.ident.unraw()
        {
            return Err(Error::new_spanned(
                method,
                "delegate `to = self` would call the same method recursively; select a different `method = name` or write a method body",
            ));
        }
        Ok(Selected {
            declaration: self,
            method,
            arguments: mapped.unwrap_or(arguments),
            projection,
        })
    }
}

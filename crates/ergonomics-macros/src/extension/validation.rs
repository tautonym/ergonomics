//! Validate a group before splitting its contract from its unchanged method bodies.

use std::collections::HashSet;

use proc_macro2::Ident;
use syn::ext::IdentExt;
use syn::{
    Error, FnArg, GenericParam, Generics, ImplItem, ImplItemFn, ItemImpl, Pat, ReturnType, Type,
};

use super::attributes::{self, Site};
use super::signature::Types;

pub(super) fn implementation(implementation: &ItemImpl, name: &Ident) -> syn::Result<()> {
    if implementation.trait_.is_some()
        || implementation.unsafety.is_some()
        || implementation.defaultness.is_some()
    {
        return Err(Error::new_spanned(
            implementation,
            "extension requires a safe inherent-style impl; existing trait impls and specialization are unsupported",
        ));
    }
    attributes::check(&implementation.attrs, Site::Group)?;
    generics(&implementation.generics)?;
    for parameter in &implementation.generics.params {
        if matches!(parameter, GenericParam::Type(parameter) if parameter.ident.unraw() == name.unraw())
        {
            return Err(Error::new_spanned(
                parameter,
                "extension trait name must differ from the impl's type parameter names",
            ));
        }
    }
    Types::owner(&implementation.self_ty)?;
    if implementation.items.is_empty() {
        return Err(Error::new_spanned(
            implementation,
            "extension requires at least one ordinary method or associated function",
        ));
    }
    let mut names = HashSet::new();
    for item in &implementation.items {
        let ImplItem::Fn(function) = item else {
            return Err(Error::new_spanned(
                item,
                "extension groups contain only ordinary methods or associated functions with bodies",
            ));
        };
        if !names.insert(function.sig.ident.unraw().to_string()) {
            return Err(Error::new_spanned(
                &function.sig.ident,
                "extension methods must have distinct names within their group",
            ));
        }
        method(function)?;
    }
    Ok(())
}

fn generics(generics: &Generics) -> syn::Result<()> {
    for parameter in &generics.params {
        let (attrs, has_default) = match parameter {
            GenericParam::Type(parameter) => (&parameter.attrs, parameter.default.is_some()),
            GenericParam::Const(parameter) => (&parameter.attrs, parameter.default.is_some()),
            GenericParam::Lifetime(parameter) => (&parameter.attrs, false),
        };
        attributes::check(attrs, Site::Parameter)?;
        if has_default {
            return Err(Error::new_spanned(
                parameter,
                "extension impl and method generic parameters cannot have defaults",
            ));
        }
    }
    Types::generics(generics)
}

fn method(function: &ImplItemFn) -> syn::Result<()> {
    if !matches!(function.vis, syn::Visibility::Inherited) {
        return Err(Error::new_spanned(
            &function.vis,
            "extension methods inherit the trait visibility; set visibility in #[ergonomics::extension(pub TraitName)]",
        ));
    }
    let signature = &function.sig;
    if function.defaultness.is_some()
        || signature.constness.is_some()
        || signature.unsafety.is_some()
        || signature.abi.is_some()
        || signature.variadic.is_some()
    {
        return Err(Error::new_spanned(
            signature,
            "extension methods require safe non-const Rust functions; unsafe, extern, variadic, and specialization forms are unsupported",
        ));
    }
    attributes::check(&function.attrs, Site::Method)?;
    if signature.asyncness.is_some() {
        for attribute in &function.attrs {
            if attribute.path().is_ident("track_caller") {
                return Err(Error::new_spanned(
                    attribute,
                    "extension does not support track_caller on async functions; caller tracking is ineffective for native async functions",
                ));
            }
        }
    }
    generics(&signature.generics)?;
    for (index, argument) in signature.inputs.iter().enumerate() {
        match argument {
            FnArg::Receiver(receiver) => {
                attributes::check(&receiver.attrs, Site::Parameter)?;
                if index != 0 || receiver.colon_token.is_some() {
                    return Err(Error::new_spanned(
                        receiver,
                        "extension receivers use ordinary self, &self, or &mut self syntax",
                    ));
                }
            }
            FnArg::Typed(argument) => {
                attributes::check(&argument.attrs, Site::Parameter)?;
                let Pat::Ident(binding) = argument.pat.as_ref() else {
                    return Err(parameter_error(&argument.pat));
                };
                if binding.by_ref.is_some() || binding.subpat.is_some() {
                    return Err(parameter_error(&argument.pat));
                }
                Types::input(&argument.ty)?;
            }
        }
    }
    if let ReturnType::Type(_, output) = &signature.output {
        Types::output(output)?;
        if signature.asyncness.is_some() {
            async_output(output)?;
        }
    }
    Ok(())
}

fn async_output(mut output: &Type) -> syn::Result<()> {
    loop {
        output = match output {
            Type::Paren(parenthesized) => &parenthesized.elem,
            Type::Group(grouped) => &grouped.elem,
            Type::Never(_) => {
                return Err(Error::new_spanned(
                    output,
                    "async extension functions cannot return the never type on Rust 1.88; use an explicit output type for the generated Future contract",
                ));
            }
            _ => return Ok(()),
        };
    }
}

fn parameter_error(pattern: &Pat) -> Error {
    Error::new_spanned(
        pattern,
        "extension parameters require simple named bindings; mut is supported but ref and destructuring are not",
    )
}

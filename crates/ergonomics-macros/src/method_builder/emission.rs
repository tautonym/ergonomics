//! Describe a method's named inputs for the existing construction engine.

use std::collections::HashSet;

use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{
    parse_quote, DeriveInput, Error, FnArg, GenericParam, Generics, ImplItemFn, Pat, ReturnType,
    TypePath,
};

use super::{attributes, defaults, generics, receiver, selection, signature};
use crate::builder::MethodTarget;

pub(super) fn expand(
    owner: &TypePath,
    implementation: &Generics,
    method: &ImplItemFn,
) -> syn::Result<TokenStream> {
    let signature = &method.sig;
    if signature.constness.is_some()
        || signature.unsafety.is_some()
        || signature.abi.is_some()
        || signature.variadic.is_some()
    {
        return Err(Error::new_spanned(signature,
            "method builders require safe, non-const Rust methods; unsafe, extern, and variadic methods are unsupported"));
    }
    if signature.asyncness.is_some() {
        if let Some(attribute) = method
            .attrs
            .iter()
            .find(|attribute| attribute.path().is_ident("track_caller"))
        {
            return Err(Error::new_spanned(
                attribute,
                "method builders do not support track_caller on async methods",
            ));
        }
    }
    attributes::generics(&signature.generics)?;
    signature::Types::generics(implementation)?;
    signature::Types::generics(&signature.generics)?;
    let retained = receiver::retain(owner, implementation, signature)?;
    let (schema_name, builder_name, entry_name) = selection::names(owner, &signature.ident);
    let merged = generics::merge(implementation, &retained.method_generics, &builder_name)?;
    let receiver_name = receiver_name(&merged, signature);
    let receiver_ty = &retained.ty;
    let mut fields = vec![quote!(#receiver_name: #receiver_ty)];
    for argument in signature.inputs.iter().skip(1) {
        let FnArg::Typed(argument) = argument else {
            return Err(Error::new_spanned(
                argument,
                "method builders require exactly one first-position self receiver",
            ));
        };
        attributes::check(&argument.attrs, attributes::Site::Parameter)?;
        defaults::check(&argument.attrs)?;
        let Pat::Ident(binding) = argument.pat.as_ref() else {
            return Err(parameter_error(&argument.pat));
        };
        if binding.by_ref.is_some() || binding.subpat.is_some() {
            return Err(parameter_error(&argument.pat));
        }
        let mut ty = argument.ty.as_ref().clone();
        signature::Types::check(&mut ty, signature::Position::Input, None)?;
        let name = &binding.ident;
        let attrs = &argument.attrs;
        fields.push(quote!(#(#attrs)* #name: #ty));
    }
    let mut return_ty = match &signature.output {
        ReturnType::Default => parse_quote!(()),
        ReturnType::Type(_, ty) => ty.as_ref().clone(),
    };
    signature::Types::check(
        &mut return_ty,
        signature::Position::Output,
        retained.lifetime,
    )?;
    let vis = &method.vis;
    let (parameters, _, where_clause) = merged.split_for_impl();
    let declaration: DeriveInput = syn::parse2(quote! {
        #vis struct #schema_name #parameters #where_clause { #(#fields,)* }
    })?;
    let name = &signature.ident;
    let arguments = generics::arguments(&signature.generics);
    let invocation = if arguments.is_empty() {
        parse_quote!(<#owner>::#name)
    } else {
        parse_quote!(<#owner>::#name::<#(#arguments),*>)
    };
    let mut finish_attrs = method
        .attrs
        .iter()
        .filter(|attribute| {
            ["must_use", "track_caller", "deprecated"]
                .iter()
                .any(|name| attribute.path().is_ident(name))
        })
        .cloned()
        .collect::<Vec<_>>();
    // The generated call deliberately invokes the selected declaration. Its
    // deprecation contract remains on the generated public entry/finalizer.
    if method
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("deprecated"))
    {
        finish_attrs.push(parse_quote!(#[allow(deprecated)]));
    }
    crate::builder::expand_method(
        declaration,
        MethodTarget {
            owner: parse_quote!(#owner),
            implementation: implementation.clone(),
            entry_generics: retained.method_generics,
            receiver: retained.entry,
            method: invocation,
            builder_name,
            entry_name,
            return_ty,
            is_async: signature.asyncness.is_some(),
            docs: method
                .attrs
                .iter()
                .filter(|attribute| attribute.path().is_ident("doc"))
                .cloned()
                .collect(),
            entry_attrs: method
                .attrs
                .iter()
                .filter(|attribute| attribute.path().is_ident("deprecated"))
                .cloned()
                .collect(),
            finish_attrs,
        },
    )
}

fn receiver_name(generics: &Generics, signature: &syn::Signature) -> Ident {
    let mut used = HashSet::new();
    for parameter in &generics.params {
        let name = match parameter {
            GenericParam::Lifetime(value) => value.lifetime.ident.to_string(),
            GenericParam::Type(value) => value.ident.unraw().to_string(),
            GenericParam::Const(value) => value.ident.unraw().to_string(),
        };
        used.insert(name);
    }
    for argument in &signature.inputs {
        if let FnArg::Typed(argument) = argument {
            if let Pat::Ident(binding) = argument.pat.as_ref() {
                used.insert(binding.ident.unraw().to_string());
            }
        }
    }
    let mut name = "__ergonomics_receiver".to_owned();
    while used.contains(&name) {
        name.push('_');
    }
    Ident::new(&name, Span::mixed_site())
}

fn parameter_error(pattern: &Pat) -> Error {
    Error::new_spanned(pattern,
        "method builder inputs require simple named parameters; destructuring and ref patterns are unsupported")
}

//! Constructor inputs over the same construction engine as records and calls.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::visit_mut::{self, VisitMut};
use syn::{
    parse_quote, Attribute, DeriveInput, Error, FnArg, GenericParam, ImplItem, ItemImpl, Meta, Pat,
    PathArguments, ReturnType, Type, TypeParamBound,
};

use crate::builder::ConstructorTarget;

pub(crate) fn expand(args: TokenStream, input: TokenStream) -> syn::Result<TokenStream> {
    if !args.is_empty() {
        return Err(Error::new_spanned(
            args,
            "the impl-level #[ergonomics::builder] attribute takes no arguments",
        ));
    }
    let mut implementation: ItemImpl = syn::parse2(input)?;
    if implementation.trait_.is_some() {
        return Err(Error::new_spanned(
            implementation.impl_token,
            "constructor builders require an inherent impl, not a trait impl",
        ));
    }
    reject_conditional(&implementation.attrs)?;

    let mut target_ty = implementation.self_ty.as_ref().clone();
    SignatureTypeCheck::check(&mut target_ty, Position::Owner)?;
    let target_name = match &target_ty {
        Type::Path(ty)
            if ty.qself.is_none()
                && ty.path.segments.iter().all(|segment| {
                    !matches!(segment.arguments, PathArguments::Parenthesized(_))
                }) =>
        {
            ty.path
                .segments
                .last()
                .expect("a type path has a segment")
                .ident
                .clone()
        }
        ty => {
            return Err(Error::new_spanned(
                ty,
                "constructor builders require a named owner type, such as `impl<T> crate::model::Store<T>`",
            ));
        }
    };
    let builder_name = format_ident!("{}Builder", target_name.unraw(), span = target_name.span());
    for parameter in &implementation.generics.params {
        let (attrs, name) = match parameter {
            GenericParam::Type(parameter) => (&parameter.attrs, Some(&parameter.ident)),
            GenericParam::Const(parameter) => (&parameter.attrs, Some(&parameter.ident)),
            GenericParam::Lifetime(parameter) => (&parameter.attrs, None),
        };
        reject_conditional(attrs)?;
        if let Some(name) = name {
            if name.unraw() == builder_name.unraw() {
                return Err(Error::new_spanned(
                    name,
                    format!(
                        "generic parameter {builder_name} conflicts with the generated builder type; rename the generic parameter"
                    ),
                ));
            }
        }
    }

    let mut selected = Vec::new();
    for (index, item) in implementation.items.iter().enumerate() {
        if let ImplItem::Fn(method) = item {
            if method.sig.ident == "builder" {
                return Err(Error::new_spanned(
                    &method.sig.ident,
                    "this impl already defines `builder`; the constructor frontend would generate the same name",
                ));
            }
            let markers: Vec<_> = method
                .attrs
                .iter()
                .filter(|attr| attr.path().is_ident("builder"))
                .collect();
            if markers.len() > 1 {
                return Err(Error::new_spanned(
                    markers[1],
                    "mark the constructor with #[builder] only once",
                ));
            }
            if let Some(marker) = markers.first() {
                if !matches!(marker.meta, Meta::Path(_)) {
                    return Err(Error::new_spanned(
                        marker,
                        "the constructor marker is #[builder]; put input options on parameters",
                    ));
                }
                selected.push(index);
            } else if method.sig.inputs.iter().any(|arg| match arg {
                FnArg::Typed(arg) => arg.attrs.iter().any(|a| a.path().is_ident("builder")),
                FnArg::Receiver(arg) => arg.attrs.iter().any(|a| a.path().is_ident("builder")),
            }) {
                return Err(Error::new_spanned(
                    &method.sig,
                    "parameter builder options require a constructor marked #[builder]",
                ));
            }
        }
    }
    if selected.len() != 1 {
        return Err(Error::new_spanned(
            implementation.impl_token,
            "mark exactly one associated constructor with #[builder] in this impl",
        ));
    }

    let ImplItem::Fn(method) = &mut implementation.items[selected[0]] else {
        unreachable!("selected associated function");
    };
    reject_conditional(&method.attrs)?;
    let signature = &method.sig;
    if signature.asyncness.is_some()
        || signature.unsafety.is_some()
        || signature.constness.is_some()
        || signature.abi.is_some()
        || signature.variadic.is_some()
    {
        return Err(Error::new_spanned(
            signature,
            "constructor builders currently support ordinary synchronous, safe, non-const Rust functions",
        ));
    }
    generics::check(
        &implementation.generics,
        &signature.generics,
        &builder_name,
        &target_ty,
    )?;
    let mut return_ty = match &signature.output {
        ReturnType::Type(_, ty) => ty.as_ref().clone(),
        _ => {
            return Err(Error::new_spanned(
                &signature.output,
                "a constructor builder must finish with Self or Result<Self, E> (the exact owner type is also accepted)",
            ));
        }
    };
    SignatureTypeCheck::check(&mut return_ty, Position::Output)?;
    if !supported_output(&return_ty, &target_ty) {
        return Err(Error::new_spanned(
            &signature.output,
            "a constructor builder must finish with Self or Result<Self, E> (the exact owner type is also accepted)",
        ));
    }

    let mut fields = Vec::new();
    for argument in &signature.inputs {
        let FnArg::Typed(argument) = argument else {
            return Err(Error::new_spanned(
                argument,
                "constructor builders require an associated function without a self receiver",
            ));
        };
        reject_conditional(&argument.attrs)?;
        let Pat::Ident(binding) = argument.pat.as_ref() else {
            return Err(Error::new_spanned(
                &argument.pat,
                "constructor builder inputs need simple named parameters",
            ));
        };
        if binding.by_ref.is_some() || binding.subpat.is_some() {
            return Err(Error::new_spanned(
                binding,
                "constructor builder inputs need simple named parameters",
            ));
        }
        let mut ty = argument.ty.as_ref().clone();
        SignatureTypeCheck::check(&mut ty, Position::Input)?;
        let name = &binding.ident;
        let attrs = &argument.attrs;
        fields.push(quote!(#(#attrs)* #name: #ty));
    }

    let generics = generics::merge(&implementation.generics, &signature.generics);
    let visibility = &method.vis;
    let constructor_name = &signature.ident;
    let (declaration_generics, _, where_clause) = generics.split_for_impl();
    // This schema supplies names, input types, and generic bounds only. The
    // actual owner may have a qualified path or specialized generic arguments.
    let declaration: DeriveInput = syn::parse2(quote! {
        #visibility struct #target_name #declaration_generics #where_clause {
            #(#fields,)*
        }
    })?;
    let target = ConstructorTarget {
        constructor: generics::invocation(&target_ty, constructor_name, &signature.generics),
        implementation: implementation.generics.clone(),
        entry_generics: signature.generics.clone(),
        check_result: !is_target(&return_ty, &target_ty),
        target_ty,
        return_ty,
        docs: method
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("doc"))
            .cloned()
            .collect(),
        finish_attrs: method
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("must_use") || attr.path().is_ident("track_caller"))
            .cloned()
            .collect(),
    };
    let generated = crate::builder::expand_constructor(declaration, target)?;

    // Preserve the callable constructor and its body. The named lifetimes are
    // needed by its stored builder inputs even when direct calls could elide
    // them, so allow that one lint on this selected method only.
    method.attrs.retain(|attr| !attr.path().is_ident("builder"));
    method
        .attrs
        .push(parse_quote!(#[allow(clippy::needless_lifetimes)]));
    for argument in &mut method.sig.inputs {
        if let FnArg::Typed(argument) = argument {
            argument
                .attrs
                .retain(|attr| !attr.path().is_ident("builder"));
        }
    }

    Ok(quote! {
        #implementation
        #generated
    })
}

fn reject_conditional(attrs: &[Attribute]) -> syn::Result<()> {
    if let Some(attr) = attrs
        .iter()
        .find(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
    {
        return Err(Error::new_spanned(
            attr,
            "constructor builders do not yet support conditional attributes inside the annotated impl",
        ));
    }
    Ok(())
}

#[path = "constructor/signature.rs"]
mod signature;
use signature::*;

#[path = "constructor/generic_names.rs"]
mod generic_names;
#[path = "constructor/generics.rs"]
mod generics;

#[cfg(test)]
#[path = "constructor_tests.rs"]
mod tests;

//! Named free-function calls over the shared construction engine.

use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::visit_mut::{self, VisitMut};
use syn::{
    parse_quote, Attribute, DeriveInput, Error, FnArg, GenericParam, ItemFn, Pat, ReturnType, Type,
    TypeParamBound,
};

use crate::builder::FunctionTarget;

pub(crate) fn expand(args: TokenStream, input: TokenStream) -> syn::Result<TokenStream> {
    if !args.is_empty() {
        return Err(Error::new_spanned(
            args,
            "the function-level #[ergonomics::builder] attribute takes no arguments",
        ));
    }
    let mut function: ItemFn = syn::parse2(input)?;
    let signature = &function.sig;
    if signature.unsafety.is_some()
        || signature.constness.is_some()
        || signature.abi.is_some()
        || signature.variadic.is_some()
    {
        return Err(Error::new_spanned(
            signature,
            "function builders require safe, non-const Rust functions",
        ));
    }

    let name = &signature.ident;
    let builder_name = builder_name(name);
    let entry_name = format_ident!("{}_builder", name.unraw(), span = name.span());
    for parameter in &signature.generics.params {
        let attrs = match parameter {
            GenericParam::Type(parameter) => {
                if parameter.ident == builder_name {
                    return Err(Error::new_spanned(
                        &parameter.ident,
                        format!(
                            "type parameter {builder_name} conflicts with the generated builder type; rename the type parameter"
                        ),
                    ));
                }
                &parameter.attrs
            }
            GenericParam::Const(parameter) => {
                if parameter.ident.unraw() == name.unraw() {
                    return Err(Error::new_spanned(
                        &parameter.ident,
                        "a const parameter cannot have the same name as the function in a function builder; rename the const parameter",
                    ));
                }
                &parameter.attrs
            }
            GenericParam::Lifetime(parameter) => &parameter.attrs,
        };
        reject_conditional(attrs)?;
    }

    let mut fields = Vec::new();
    for argument in &signature.inputs {
        let FnArg::Typed(argument) = argument else {
            return Err(Error::new_spanned(
                argument,
                "function builders do not support a self receiver",
            ));
        };
        reject_conditional(&argument.attrs)?;
        let Pat::Ident(binding) = argument.pat.as_ref() else {
            return Err(Error::new_spanned(
                &argument.pat,
                "function builder inputs need simple named parameters",
            ));
        };
        if binding.by_ref.is_some() || binding.subpat.is_some() {
            return Err(Error::new_spanned(
                binding,
                "function builder inputs need simple named parameters",
            ));
        }
        let mut ty = argument.ty.as_ref().clone();
        SignatureTypeCheck::check(&mut ty, Position::Input)?;
        let ident = &binding.ident;
        let attrs = &argument.attrs;
        fields.push(quote!(#(#attrs)* #ident: #ty));
    }

    let mut return_ty = match &signature.output {
        ReturnType::Default => parse_quote!(()),
        ReturnType::Type(_, ty) => ty.as_ref().clone(),
    };
    SignatureTypeCheck::check(&mut return_ty, Position::Output)?;

    let visibility = &function.vis;
    let (generics, _, where_clause) = signature.generics.split_for_impl();
    // This is a description of the inputs, not a second user-facing record.
    // The shared engine emits only the builder, states, setters, and finish API.
    let conditions = function
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"));
    let declaration: DeriveInput = syn::parse2(quote! {
        #(#conditions)*
        #visibility struct #name #generics #where_clause {
            #(#fields,)*
        }
    })?;
    let arguments = signature
        .generics
        .params
        .iter()
        .filter_map(|parameter| match parameter {
            GenericParam::Type(parameter) => {
                let ident = &parameter.ident;
                Some(quote!(#ident))
            }
            GenericParam::Const(parameter) => {
                let ident = &parameter.ident;
                Some(quote!(#ident))
            }
            // Explicit lifetime arguments are invalid for late-bound lifetimes.
            // Rust infers them from the already-typed, finalized input values.
            GenericParam::Lifetime(_) => None,
        })
        .collect::<Vec<_>>();
    let function_path = if arguments.is_empty() {
        parse_quote!(#name)
    } else {
        parse_quote!(#name::<#(#arguments),*>)
    };
    let target = FunctionTarget {
        function: function_path,
        builder_name,
        entry_name,
        return_ty,
        is_async: signature.asyncness.is_some(),
        docs: function
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("doc"))
            .cloned()
            .collect(),
        finish_attrs: function
            .attrs
            .iter()
            .filter(|attr| {
                attr.path().is_ident("must_use")
                    || (signature.asyncness.is_none() && attr.path().is_ident("track_caller"))
            })
            .cloned()
            .collect(),
    };
    let generated = crate::builder::expand_function(declaration, target)?;

    // Preserve the callable function, including its original body, visibility,
    // asyncness, generic bounds, and remaining attributes. Only helper options
    // belong to this frontend rather than the ordinary Rust function.
    for argument in &mut function.sig.inputs {
        if let FnArg::Typed(argument) = argument {
            argument
                .attrs
                .retain(|attr| !attr.path().is_ident("builder"));
        }
    }
    Ok(quote! {
        // The named lifetimes are needed by the generated stored inputs, even
        // when the original direct function could elide them in isolation.
        #[allow(clippy::needless_lifetimes)]
        #function
        #generated
    })
}

fn builder_name(function: &Ident) -> Ident {
    let source = function.unraw().to_string();
    // Leading underscores may be what makes the original name a legal Rust
    // identifier, for example `_2d_plot`. Retaining them also keeps `_read`
    // distinct from `read` and gives all-underscore names a valid expansion.
    let leading = source
        .chars()
        .take_while(|character| *character == '_')
        .count();
    let mut name = "_".repeat(leading);
    for word in source[leading..].split('_') {
        let mut characters = word.chars();
        if let Some(first) = characters.next() {
            name.extend(first.to_uppercase());
            name.extend(characters);
        }
    }
    name.push_str("Builder");
    format_ident!("{name}", span = function.span())
}

fn reject_conditional(attrs: &[Attribute]) -> syn::Result<()> {
    if let Some(attr) = attrs
        .iter()
        .find(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
    {
        return Err(Error::new_spanned(
            attr,
            "function builders do not support conditional parameter or generic attributes",
        ));
    }
    Ok(())
}

#[path = "function/signature.rs"]
mod signature;
use signature::*;

#[cfg(test)]
#[path = "function_tests.rs"]
mod tests;

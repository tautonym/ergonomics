//! Emit one ordinary trait and one matching implementation without forwarding bodies.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{
    parse_quote, FnArg, GenericParam, ImplItem, ItemImpl, ItemTrait, Pat, ReturnType, TraitItem,
    TraitItemFn,
};

use super::attributes;
use super::options::Options;

pub(super) fn expand(mut implementation: ItemImpl, options: Options) -> syn::Result<TokenStream> {
    let name = &options.name;
    let visibility = &options.visibility;
    let mut declaration: ItemTrait = parse_quote!(#visibility trait #name {});
    declaration.generics = implementation.generics.clone();
    declaration.attrs = attributes::declaration(&implementation.attrs);
    implementation.attrs = attributes::implementation(&implementation.attrs);
    for item in &mut implementation.items {
        let ImplItem::Fn(function) = item else {
            unreachable!("validated function group");
        };
        let mut method = TraitItemFn {
            attrs: attributes::declaration(&function.attrs),
            sig: function.sig.clone(),
            default: None,
            semi_token: Some(Default::default()),
        };
        if method.sig.asyncness.take().is_some() {
            let output = match &method.sig.output {
                ReturnType::Default => parse_quote!(()),
                ReturnType::Type(_, output) => output.as_ref().clone(),
            };
            // Trait RPIT captures the authored generics without an added Send policy.
            method.sig.output = parse_quote!(-> impl ::core::future::Future<Output = #output>);
        }
        for argument in &mut method.sig.inputs {
            match argument {
                FnArg::Receiver(receiver) if receiver.reference.is_none() => {
                    receiver.mutability = None;
                }
                FnArg::Typed(argument) => {
                    let Pat::Ident(binding) = argument.pat.as_mut() else {
                        unreachable!("validated named parameter");
                    };
                    binding.mutability = None;
                }
                _ => {}
            }
        }
        function.attrs = attributes::implementation(&function.attrs);
        declaration.items.push(TraitItem::Fn(method));
    }
    let arguments = implementation
        .generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Lifetime(parameter) => {
                let name = &parameter.lifetime;
                quote!(#name)
            }
            GenericParam::Type(parameter) => {
                let name = &parameter.ident;
                quote!(#name)
            }
            GenericParam::Const(parameter) => {
                let name = &parameter.ident;
                quote!({ #name })
            }
        })
        .collect::<Vec<_>>();
    let path = if arguments.is_empty() {
        syn::parse2(quote!(#name))?
    } else {
        syn::parse2(quote!(#name<#(#arguments),*>))?
    };
    implementation.trait_ = Some((None, path, Default::default()));
    Ok(quote!(#declaration #implementation))
}

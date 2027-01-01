//! Keep the original function independent and forward through its module path.

use proc_macro2::{Ident, TokenStream};
use quote::quote;
use syn::{FnArg, GenericParam, ItemFn, Pat};

use super::generics::Partition;
use super::receiver::Receiver;

pub(super) fn implementation(
    function: &ItemFn,
    receiver: &Receiver,
    partition: &Partition,
    name: Option<Ident>,
) -> TokenStream {
    let mut signature = function.sig.clone();
    signature.generics = partition.method.clone();
    let original = &function.sig.ident;
    signature.ident = name.unwrap_or_else(|| original.clone());
    let mut arguments = Vec::new();
    for (index, parameter) in signature.inputs.iter_mut().enumerate() {
        if index == 0 {
            *parameter = receiver.argument.clone();
            continue;
        }
        let FnArg::Typed(parameter) = parameter else {
            unreachable!("validated named inputs");
        };
        let Pat::Ident(binding) = parameter.pat.as_mut() else {
            unreachable!("validated named inputs");
        };
        binding.mutability = None;
        arguments.push(binding.ident.clone());
    }
    let generics = function
        .sig
        .generics
        .params
        .iter()
        .filter_map(|parameter| match parameter {
            GenericParam::Type(parameter) => {
                let name = &parameter.ident;
                Some(quote!(#name))
            }
            GenericParam::Const(parameter) => {
                let name = &parameter.ident;
                Some(quote!({ #name }))
            }
            // Named lifetimes can be late-bound; infer them from typed arguments.
            GenericParam::Lifetime(_) => None,
        })
        .collect::<Vec<_>>();
    let call = if generics.is_empty() {
        quote!(self::#original(self #(, #arguments)*))
    } else {
        quote!(self::#original::<#(#generics),*>(self #(, #arguments)*))
    };
    let call = if signature.asyncness.is_some() {
        quote!(#call.await)
    } else {
        call
    };
    let attributes = &function.attrs;
    let call = if attributes
        .iter()
        .any(|attribute| attribute.path().is_ident("deprecated"))
    {
        // The forwarding call is an implementation detail of the deprecated API.
        quote!(#[allow(deprecated)] { #call })
    } else {
        call
    };
    let visibility = &function.vis;
    let owner = &receiver.owner;
    let (owner_generics, _, owner_where) = partition.owner.split_for_impl();
    // Relocated bounds stay inside the function's reviewed lint policy.
    let header_attributes = attributes.iter().filter(|attribute| {
        partition.generic_owner
            && ["allow", "warn", "deny", "forbid"]
                .iter()
                .any(|name| attribute.path().is_ident(name))
    });
    quote! {
        #(#header_attributes)*
        impl #owner_generics #owner #owner_where {
            #(#attributes)*
            #visibility #signature {
                #call
            }
        }
    }
}

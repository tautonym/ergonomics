//! A direct method call, optionally awaited, with no inferred ownership policy.

use quote::quote;
use syn::{parse_quote, GenericParam, ImplItemFn};

use super::declaration::{Declaration, Selected};
use super::options::{Options, Target};

pub(super) fn method(selected: Selected, options: &Options) -> ImplItemFn {
    let Selected {
        declaration,
        method,
        arguments,
        projection,
    } = selected;
    let Declaration {
        attrs,
        visibility,
        signature,
    } = declaration;
    let generics = signature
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
            GenericParam::Lifetime(_) => None,
        })
        .collect::<Vec<_>>();
    let turbofish = (!generics.is_empty()).then(|| quote!(::<#(#generics),*>));
    let target = match projection {
        Some(projection) => projection.target(),
        None => match &options.target {
            Target::Owner => quote!(self),
            Target::Members(members) => quote!(self #(.#members)*),
        },
    };
    let call = quote!(#target .#method #turbofish (#(#arguments),*));
    let block = if signature.asyncness.is_some() {
        parse_quote!({ #call.await })
    } else {
        parse_quote!({ #call })
    };
    ImplItemFn {
        attrs,
        vis: visibility,
        defaultness: None,
        sig: signature,
        block,
    }
}

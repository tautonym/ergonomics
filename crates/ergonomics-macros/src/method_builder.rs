//! Named instance calls retain their receiver in the shared builder state.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, Error, FnArg, ImplItem, ItemImpl, Meta};

mod attributes;
mod defaults;
mod emission;
mod generics;
mod receiver;
mod selection;
mod signature;

pub(crate) fn has_selection(implementation: &ItemImpl) -> bool {
    implementation.items.iter().any(|item| {
        matches!(item, ImplItem::Fn(method)
            if method.sig.receiver().is_some() && marked(&method.attrs))
    })
}

pub(crate) fn expand(args: TokenStream, mut implementation: ItemImpl) -> syn::Result<TokenStream> {
    if !args.is_empty() {
        return Err(Error::new_spanned(
            args,
            "the impl-level #[ergonomics::builder] attribute takes no arguments",
        ));
    }
    if implementation.trait_.is_some() {
        return Err(Error::new_spanned(
            implementation.impl_token,
            "method builders require an inherent impl, not a trait impl",
        ));
    }
    if implementation.unsafety.is_some() || implementation.defaultness.is_some() {
        return Err(Error::new_spanned(
            implementation.impl_token,
            "method builders require an ordinary safe inherent impl",
        ));
    }
    attributes::check(&implementation.attrs, attributes::Site::Group)?;
    attributes::generics(&implementation.generics)?;
    let owner = selection::owner(&implementation)?;
    let chosen = selection::methods(&implementation, &owner)?;
    let mut builders = Vec::new();
    for index in chosen {
        let ImplItem::Fn(method) = &mut implementation.items[index] else {
            unreachable!("selected receiver method");
        };
        builders.push(emission::expand(&owner, &implementation.generics, method)?);
        method
            .attrs
            .retain(|attribute| !attribute.path().is_ident("builder"));
        method
            .attrs
            .push(syn::parse_quote!(#[allow(clippy::needless_lifetimes)]));
        for argument in &mut method.sig.inputs {
            if let FnArg::Typed(argument) = argument {
                argument
                    .attrs
                    .retain(|attribute| !attribute.path().is_ident("builder"));
            }
        }
    }
    let original = if implementation
        .items
        .iter()
        .any(|item| matches!(item, ImplItem::Fn(method) if marked(&method.attrs)))
    {
        // The associated-constructor frontend retains its established contract.
        crate::constructor::expand(TokenStream::new(), quote!(#implementation))?
    } else {
        quote!(#implementation)
    };
    Ok(quote!(#original #(#builders)*))
}

fn marked(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .any(|attribute| attribute.path().is_ident("builder"))
}

fn marker(attributes: &[Attribute]) -> syn::Result<bool> {
    let mut found = false;
    for attribute in attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("builder"))
    {
        if found {
            return Err(Error::new_spanned(
                attribute,
                "mark a method with #[builder] only once",
            ));
        }
        if !matches!(attribute.meta, Meta::Path(_)) {
            return Err(Error::new_spanned(
                attribute,
                "mark a method with bare #[builder]; put input options on parameters",
            ));
        }
        found = true;
    }
    Ok(found)
}

#[cfg(test)]
#[path = "method_builder_tests.rs"]
mod tests;

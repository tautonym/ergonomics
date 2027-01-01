//! Selected component operations through authored inherent or trait methods.

use std::collections::HashMap;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{Error, Ident, ImplItem, Item};

mod attributes;
mod declaration;
mod emission;
mod options;
mod receiver;

use attributes::{reject_helper, Site};
use declaration::Declaration;
use options::Options;

pub(crate) fn expand(args: TokenStream, input: TokenStream) -> syn::Result<TokenStream> {
    let options: Options = syn::parse2(args)?;
    let mut implementation = match syn::parse2::<Item>(input)? {
        Item::Impl(implementation) => implementation,
        item => {
            return Err(Error::new_spanned(
                item,
                "#[ergonomics::delegate] expects an inherent impl or an ordinary safe trait impl",
            ));
        }
    };
    let trait_impl = implementation.trait_.is_some();
    if implementation
        .trait_
        .as_ref()
        .is_some_and(|(negative, _, _)| negative.is_some())
    {
        return Err(Error::new_spanned(
            implementation.impl_token,
            "delegate requires a positive trait impl; negative impls cannot delegate methods",
        ));
    }
    if implementation.unsafety.is_some() || implementation.defaultness.is_some() {
        let message = if trait_impl {
            "delegate requires an ordinary safe trait impl; unsafe and default impls are unsupported"
        } else {
            "delegate requires an ordinary safe inherent impl"
        };
        return Err(Error::new_spanned(implementation.impl_token, message));
    }
    attributes::check(&implementation.attrs, Site::Group)?;
    attributes::check_generics(&implementation.generics)?;

    let mut generated = 0;
    let mut names = HashMap::new();
    let mut items = Vec::new();
    for item in implementation.items {
        match item {
            ImplItem::Verbatim(tokens) => {
                let declaration = syn::parse2::<Declaration>(tokens.clone()).map_err(|_| {
                    Error::new_spanned(
                        tokens,
                        "delegate supports signature-only methods ending in `;`, ordinary method bodies, and associated constants",
                    )
                })?;
                register_name(&mut names, &declaration.signature.ident)?;
                items.push(ImplItem::Fn(emission::method(
                    declaration.check(&options.target)?,
                    &options,
                )));
                generated += 1;
            }
            ImplItem::Fn(method) => {
                reject_helper(&method.attrs)?;
                // Preserve authored cfg alternatives and let Rust select them.
                if !method.attrs.iter().any(|attribute| {
                    attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr")
                }) {
                    register_name(&mut names, &method.sig.ident)?;
                }
                items.push(ImplItem::Fn(method));
            }
            ImplItem::Const(constant) => {
                reject_helper(&constant.attrs)?;
                items.push(ImplItem::Const(constant));
            }
            ImplItem::Type(associated) if trait_impl => {
                reject_helper(&associated.attrs)?;
                items.push(ImplItem::Type(associated));
            }
            item => {
                return Err(Error::new_spanned(
                    item,
                    "delegate supports signature-only methods, ordinary method bodies, and associated constants",
                ));
            }
        }
    }
    if generated == 0 {
        return Err(Error::new_spanned(
            implementation.impl_token,
            "delegate requires at least one signature-only method ending in `;`",
        ));
    }
    implementation.items = items;
    Ok(quote!(#implementation))
}

fn register_name(names: &mut HashMap<String, Span>, name: &Ident) -> syn::Result<()> {
    let key = name.unraw().to_string();
    if let Some(previous) = names.get(&key) {
        let mut error = Error::new(
            name.span(),
            format!("delegate impl defines `{key}` more than once"),
        );
        error.combine(Error::new(*previous, "the first method is here"));
        return Err(error);
    }
    names.insert(key, name.span());
    Ok(())
}

#[cfg(test)]
#[path = "delegate_tests.rs"]
mod tests;

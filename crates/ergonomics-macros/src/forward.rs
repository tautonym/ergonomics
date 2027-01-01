//! Explicit, typed field forwarding within an ordinary inherent impl.

use std::collections::HashMap;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::{Attribute, Error, Ident, ImplItem, Item};

mod declaration;
mod emission;
mod options;

use declaration::Declaration;
use options::Options;

pub(crate) fn expand(args: TokenStream, input: TokenStream) -> syn::Result<TokenStream> {
    let options: Options = syn::parse2(args)?;
    let mut implementation = match syn::parse2::<Item>(input)? {
        Item::Impl(implementation) => implementation,
        item => {
            return Err(Error::new_spanned(
                item,
                "#[ergonomics::forward] expects an inherent impl",
            ));
        }
    };
    if implementation.trait_.is_some() {
        return Err(Error::new_spanned(
            implementation.impl_token,
            "field forwarding requires an inherent impl, not a trait impl",
        ));
    }
    if implementation.unsafety.is_some() || implementation.defaultness.is_some() {
        return Err(Error::new_spanned(
            implementation.impl_token,
            "field forwarding requires an ordinary safe inherent impl",
        ));
    }
    reject_conditional(&implementation.attrs)?;
    reject_marker(&implementation.attrs)?;

    let mut generated = 0;
    let mut names = HashMap::new();
    let mut items = Vec::new();
    for item in implementation.items {
        match item {
            ImplItem::Verbatim(tokens) => {
                let declaration = syn::parse2::<Declaration>(tokens.clone()).map_err(|_| {
                    Error::new_spanned(
                        tokens,
                        "forward supports signature-only methods ending in `;`, ordinary method bodies, and associated constants",
                    )
                })?;
                register_name(&mut names, &declaration.signature.ident)?;
                let selected = declaration.check(options.mode)?;
                items.push(ImplItem::Fn(emission::method(selected, &options)));
                generated += 1;
            }
            ImplItem::Fn(method) => {
                reject_marker(&method.attrs)?;
                // Rust may retain only one of several cfg alternatives. Their
                // original attributes and bodies stay together, so let Rust
                // diagnose any surviving collision after condition filtering.
                if !method.attrs.iter().any(|attribute| {
                    attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr")
                }) {
                    register_name(&mut names, &method.sig.ident)?;
                }
                items.push(ImplItem::Fn(method));
            }
            ImplItem::Const(constant) => {
                reject_marker(&constant.attrs)?;
                items.push(ImplItem::Const(constant));
            }
            item => {
                return Err(Error::new_spanned(
                    item,
                    "forward supports signature-only methods, ordinary method bodies, and associated constants",
                ));
            }
        }
    }
    if generated == 0 {
        return Err(Error::new_spanned(
            implementation.impl_token,
            "forward requires at least one signature-only method ending in `;`",
        ));
    }
    implementation.items = items;
    Ok(quote!(#implementation))
}

pub(super) fn reject_conditional(attributes: &[Attribute]) -> syn::Result<()> {
    if let Some(attribute) = attributes
        .iter()
        .find(|attribute| attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr"))
    {
        return Err(Error::new_spanned(
            attribute,
            "forward does not support conditional attributes remaining on the impl or a selected signature; gate the complete impl or module before expansion",
        ));
    }
    Ok(())
}

fn reject_marker(attributes: &[Attribute]) -> syn::Result<()> {
    if let Some(attribute) = attributes
        .iter()
        .find(|attribute| attribute.path().is_ident("forward"))
    {
        return Err(Error::new_spanned(
            attribute,
            "put #[forward(field = member)] only on a signature-only method ending in `;`",
        ));
    }
    Ok(())
}

fn register_name(names: &mut HashMap<String, Span>, name: &Ident) -> syn::Result<()> {
    let key = name.unraw().to_string();
    if let Some(previous) = names.get(&key) {
        let mut error = Error::new(
            name.span(),
            format!("forward impl defines `{key}` more than once"),
        );
        error.combine(Error::new(*previous, "the first method is here"));
        return Err(error);
    }
    names.insert(key, name.span());
    Ok(())
}

#[cfg(test)]
#[path = "forward_tests.rs"]
mod tests;

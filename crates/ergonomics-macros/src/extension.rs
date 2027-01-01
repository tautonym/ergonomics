//! Define one extension trait and its implementation from an ordinary method group.

use proc_macro2::TokenStream;
use syn::{Error, Item};

mod attributes;
mod emission;
mod options;
mod signature;
mod validation;

pub(crate) fn expand(args: TokenStream, input: TokenStream) -> syn::Result<TokenStream> {
    let options: options::Options = syn::parse2(args)?;
    let implementation = match syn::parse2::<Item>(input)? {
        Item::Impl(implementation) => implementation,
        item => {
            return Err(Error::new_spanned(
                item,
                "#[ergonomics::extension] expects an inherent-style impl containing methods",
            ));
        }
    };
    validation::implementation(&implementation, &options.name)?;
    emission::expand(implementation, options)
}

#[cfg(test)]
#[path = "extension_tests.rs"]
mod tests;

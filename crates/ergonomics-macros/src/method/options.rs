//! The selected method name is the only option in the initial inherent surface.

use syn::parse::{Parse, ParseStream};
use syn::{Error, Ident, Token};

#[derive(Default)]
pub(super) struct Options {
    pub name: Option<Ident>,
}

impl Parse for Options {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut options = Self::default();
        while !input.is_empty() {
            let key: Ident = input.parse()?;
            if key != "name" {
                return Err(Error::new_spanned(
                    key,
                    "unknown method option; expected name = method_name",
                ));
            }
            if options.name.is_some() {
                return Err(Error::new_spanned(key, "duplicate method name option"));
            }
            input.parse::<Token![=]>()?;
            options.name = Some(input.parse()?);
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(options)
    }
}

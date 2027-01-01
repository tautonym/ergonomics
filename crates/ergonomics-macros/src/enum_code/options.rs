//! Parse the independent container policies and explicit per-variant strings.

use super::{Attribute, Code, Error, LitStr, Options, Variant};
use syn::parse::{Parse, ParseStream};
use syn::{Ident, Meta, Token};

pub(super) fn container(attributes: &[Attribute]) -> syn::Result<Options> {
    let Some(attribute) = single_attribute(attributes, "on the enum")? else {
        return Ok(Options::default());
    };
    if !matches!(&attribute.meta, Meta::List(list) if !list.tokens.is_empty()) {
        return Err(Error::new_spanned(
            attribute,
            "EnumCode container options must select `display` or `from_str`, or opt into `catalog`",
        ));
    }
    let mut options = Options::default();
    attribute.parse_nested_meta(|meta| {
        let slot = if meta.path.is_ident("display") {
            &mut options.display
        } else if meta.path.is_ident("from_str") {
            &mut options.from_str
        } else if meta.path.is_ident("catalog") {
            &mut options.catalog
        } else {
            return Err(meta.error(
                "unknown EnumCode option; expected `display` or `from_str`, or opt into `catalog`",
            ));
        };
        if *slot {
            return Err(meta.error("duplicate EnumCode option"));
        }
        if !meta.input.is_empty() && !meta.input.peek(Token![,]) {
            return Err(meta.error("EnumCode options are flags and take no value"));
        }
        *slot = true;
        Ok(())
    })?;
    Ok(options)
}

pub(super) fn variant(variant: &Variant) -> syn::Result<Code<'_>> {
    let attribute = single_attribute(&variant.attrs, "per variant")?.ok_or_else(|| {
        Error::new_spanned(
            &variant.ident,
            "each EnumCode variant requires #[code(\"canonical\")]",
        )
    })?;
    if !matches!(&attribute.meta, Meta::List(_)) {
        return Err(Error::new_spanned(
            attribute,
            "EnumCode variants require a canonical string literal first",
        ));
    }
    let parsed = attribute.parse_args::<Strings>()?;
    Ok(Code {
        variant,
        canonical: parsed.canonical,
        aliases: parsed.aliases,
    })
}

fn single_attribute<'a>(
    attributes: &'a [Attribute],
    scope: &str,
) -> syn::Result<Option<&'a Attribute>> {
    let mut selected = attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("code"));
    let first = selected.next();
    if let Some(duplicate) = selected.next() {
        let mut error =
            Error::new_spanned(duplicate, format!("use one #[code(...)] attribute {scope}"));
        if let Some(first) = first {
            error.combine(Error::new_spanned(first, "first declared here"));
        }
        return Err(error);
    }
    Ok(first)
}

struct Strings {
    canonical: LitStr,
    aliases: Vec<LitStr>,
}

impl Parse for Strings {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let canonical = input.parse::<LitStr>().map_err(|_| {
            input.error("EnumCode variants require a canonical string literal first")
        })?;
        if canonical.value().is_empty() {
            return Err(Error::new_spanned(
                canonical,
                "EnumCode canonical code must not be empty",
            ));
        }
        let mut aliases = Vec::new();
        while !input.is_empty() {
            input.parse::<Token![,]>()?;
            if input.is_empty() {
                break;
            }
            let option = input.parse::<Ident>().map_err(|_| {
                input.error("unknown EnumCode variant option; expected `alias = \"...\"`")
            })?;
            if option != "alias" {
                return Err(Error::new_spanned(
                    option,
                    "unknown EnumCode variant option; expected `alias = \"...\"`",
                ));
            }
            input.parse::<Token![=]>()?;
            let alias = input
                .parse::<LitStr>()
                .map_err(|_| input.error("EnumCode aliases must be string literals"))?;
            if alias.value().is_empty() {
                return Err(Error::new_spanned(
                    alias,
                    "EnumCode alias must not be empty",
                ));
            }
            aliases.push(alias);
        }
        Ok(Self { canonical, aliases })
    }
}

use syn::parse::Parse;
use syn::{parenthesized, Attribute, DeriveInput, Error, Meta, Token, WherePredicate};

#[derive(Default)]
pub(super) struct TypeOptions {
    pub(super) explicit: bool,
    pub(super) non_exhaustive: bool,
    pub(super) named: bool,
    pub(super) display: bool,
    pub(super) bounds: Option<Vec<WherePredicate>>,
}

impl TypeOptions {
    pub(super) fn parse(input: &DeriveInput) -> syn::Result<Self> {
        let mut result = Self::default();
        let Some(attribute) = one_attribute(&input.attrs, "type")? else {
            return Ok(result);
        };
        require_list(
            attribute,
            "expected #[debug(explicit)] or #[debug(bound(...))] on a type",
        )?;
        attribute.parse_nested_meta(|meta| {
            if meta.path.is_ident("explicit") {
                if result.explicit {
                    return Err(meta.error("duplicate Debug explicit option"));
                }
                if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
                    return Err(meta.error("explicit is a flag; use #[debug(explicit)]"));
                }
                result.explicit = true;
            } else if meta.path.is_ident("non_exhaustive") {
                if result.non_exhaustive {
                    return Err(meta.error("duplicate Debug non_exhaustive option"));
                }
                if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
                    return Err(
                        meta.error("non_exhaustive is a flag; use #[debug(non_exhaustive)]")
                    );
                }
                result.non_exhaustive = true;
            } else if meta.path.is_ident("named") {
                if result.named {
                    return Err(meta.error("duplicate Debug named option"));
                }
                if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
                    return Err(meta.error("named is a flag; use #[debug(named)]"));
                }
                result.named = true;
            } else if meta.path.is_ident("display") {
                if result.display {
                    return Err(meta.error("duplicate Debug display option"));
                }
                if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
                    return Err(meta.error("display is a flag; use #[debug(display)]"));
                }
                result.display = true;
            } else if meta.path.is_ident("bound") {
                if result.bounds.is_some() {
                    return Err(meta.error("duplicate Debug bound option"));
                }
                if !meta.input.peek(syn::token::Paren) {
                    return Err(meta.error(
                        "expected bound(predicate, ...); use bound() for no inferred predicates",
                    ));
                }
                let content;
                parenthesized!(content in meta.input);
                let predicates = content.parse_terminated(WherePredicate::parse, Token![,])?;
                result.bounds = Some(predicates.into_iter().collect());
            } else {
                return Err(
                    meta.error("unknown Debug type option; expected explicit or bound(...)")
                );
            }
            Ok(())
        })?;
        if result.display && (result.explicit || result.non_exhaustive || result.named) {
            return Err(Error::new_spanned(
                attribute,
                "Debug display cannot be combined with explicit, non_exhaustive, or named",
            ));
        }
        if !result.explicit
            && !result.non_exhaustive
            && !result.named
            && !result.display
            && result.bounds.is_none()
        {
            return Err(Error::new_spanned(
                attribute,
                "empty #[debug(...)] type attribute; select explicit or bound(...), or omit the attribute",
            ));
        }
        Ok(result)
    }
}

pub(super) fn one_attribute<'a>(
    attributes: &'a [Attribute],
    location: &str,
) -> syn::Result<Option<&'a Attribute>> {
    let mut attributes = attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("debug"));
    let first = attributes.next();
    if let Some(duplicate) = attributes.next() {
        let mut error = Error::new_spanned(
            duplicate,
            format!("use one #[debug(...)] attribute per {location}"),
        );
        error.combine(Error::new_spanned(
            first.expect("a duplicate has a first attribute"),
            "the first #[debug] attribute is here",
        ));
        return Err(error);
    }
    Ok(first)
}

pub(super) fn require_list(attribute: &Attribute, message: &str) -> syn::Result<()> {
    if matches!(attribute.meta, Meta::List(_)) {
        Ok(())
    } else {
        Err(Error::new_spanned(attribute, message))
    }
}

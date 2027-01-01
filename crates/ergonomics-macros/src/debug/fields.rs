use super::options::{one_attribute, require_list};
use syn::parse::Parse;
use syn::{parenthesized, Error, Expr, ExprPath, Field, Ident, LitStr, Token};

pub(super) struct FieldOptions {
    pub(super) policy: FieldPolicy,
    pub(super) rename: Option<LitStr>,
    pub(super) flatten: Option<Vec<Ident>>,
    pub(super) unquoted: bool,
}

pub(super) enum FieldPolicy {
    Show,
    Redact(LitStr),
    Skip,
    Omit,
    Summary(ExprPath),
}

impl FieldOptions {
    pub(super) fn parse(field: &Field, explicit: bool) -> syn::Result<Self> {
        let mut selected = None;
        let mut rename = None;
        let mut flatten = None;
        let mut unquoted = false;
        if let Some(attribute) = one_attribute(&field.attrs, "field")? {
            require_list(
                attribute,
                "expected #[debug(show)] or #[debug(redact)] on a field; also supported: #[debug(skip)], #[debug(omit)], or #[debug(summary = path)]",
            )?;
            attribute.parse_nested_meta(|meta| {
                if meta.path.is_ident("rename") {
                    if rename.is_some() {
                        return Err(meta.error("duplicate Debug rename option"));
                    }
                    if !meta.input.peek(Token![=]) {
                        return Err(meta.error("Debug rename requires a string literal; use rename = \"label\""));
                    }
                    rename = Some(meta.value()?.parse::<LitStr>().map_err(|_| {
                        meta.error("Debug rename requires a string literal")
                    })?);
                } else if meta.path.is_ident("flatten") {
                    if flatten.is_some() {
                        return Err(meta.error("duplicate Debug flatten option"));
                    }
                    if !meta.input.peek(syn::token::Paren) {
                        return Err(meta.error("Debug flatten requires a nonempty list of named members; use flatten(member, ...)"));
                    }
                    let content;
                    parenthesized!(content in meta.input);
                    let members = content.parse_terminated(Ident::parse, Token![,])
                        .map_err(|_| meta.error("Debug flatten requires a nonempty list of named members"))?;
                    if members.is_empty() {
                        return Err(meta.error("Debug flatten requires a nonempty list of named members"));
                    }
                    flatten = Some(members.into_iter().collect());
                } else if meta.path.is_ident("unquoted") {
                    if unquoted {
                        return Err(meta.error("duplicate Debug unquoted option"));
                    }
                    if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
                        return Err(meta.error("unquoted is a flag; use #[debug(redact, unquoted)]"));
                    }
                    unquoted = true;
                } else {
                    if selected.is_some() {
                        return Err(meta.error(
                            "select exactly one Debug field policy: show or redact; skip, omit, and summary = path are also available",
                        ));
                    }
                    selected = Some(FieldPolicy::parse(meta)?);
                }
                Ok(())
            })?;
            if selected.is_none() && rename.is_none() && flatten.is_none() && !unquoted {
                return Err(Error::new_spanned(
                    attribute,
                    "empty Debug field policy; select show or redact; also supported: skip, omit, or summary = path",
                ));
            }
        }
        let policy = match selected {
            Some(policy) => policy,
            None if explicit => return Err(Error::new_spanned(
                field,
                "Debug explicit mode requires #[debug(show)] or #[debug(redact)] on every field; skip, omit, and summary = path are also explicit policies",
            )),
            None => FieldPolicy::Show,
        };
        let options = Self {
            policy,
            rename,
            flatten,
            unquoted,
        };
        super::layout::validate_field(field, &options)?;
        Ok(options)
    }
}

impl FieldPolicy {
    fn parse(meta: syn::meta::ParseNestedMeta<'_>) -> syn::Result<Self> {
        Ok(if meta.path.is_ident("show") {
            if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
                return Err(meta.error("show is a flag; use #[debug(show)]"));
            }
            Self::Show
        } else if meta.path.is_ident("redact") {
            let marker = if meta.input.peek(Token![=]) {
                meta.value()?
                    .parse::<LitStr>()
                    .map_err(|_| meta.error("Debug redaction marker must be a string literal"))?
            } else if meta.input.peek(syn::token::Paren) {
                return Err(meta.error("use #[debug(redact)] or #[debug(redact = \"literal\")]"));
            } else {
                LitStr::new("[redacted]", meta.path.segments[0].ident.span())
            };
            Self::Redact(marker)
        } else if meta.path.is_ident("skip") {
            if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
                return Err(meta.error("skip is a flag; use #[debug(skip)]"));
            }
            Self::Skip
        } else if meta.path.is_ident("omit") {
            if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
                return Err(meta.error("omit is a flag; use #[debug(omit)]"));
            }
            Self::Omit
        } else if meta.path.is_ident("summary") {
            if !meta.input.peek(Token![=]) {
                return Err(meta.error("summary requires a function path; use summary = path"));
            }
            let expression: Expr = meta.value()?.parse()?;
            let Expr::Path(path) = expression else {
                return Err(Error::new_spanned(
                    expression,
                    "Debug summary requires an attribute-free function path",
                ));
            };
            super::summary::validate(&path)?;
            Self::Summary(path)
        } else {
            return Err(meta.error(
                "unknown Debug field option; expected show or redact; also supported: skip, omit, or summary = path",
            ));
        })
    }
}

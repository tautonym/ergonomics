use super::*;

pub(super) fn parse_options(input: &DeriveInput) -> syn::Result<Options> {
    let mut attributes = input
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("value"));
    let Some(attribute) = attributes.next() else {
        return Err(Error::new_spanned(
            &input.ident,
            "add #[value(...)] and select at least one operation",
        ));
    };
    if let Some(duplicate) = attributes.next() {
        let mut error = Error::new_spanned(duplicate, "use one #[value(...)] attribute per struct");
        error.combine(Error::new_spanned(attribute, "the first #[value] is here"));
        return Err(error);
    }
    if !matches!(&attribute.meta, Meta::List(_)) {
        return Err(Error::new_spanned(
            attribute,
            "expected #[value(...)] with selected operations",
        ));
    }

    let mut options = Options::default();
    let mut seen = HashSet::new();
    attribute.parse_nested_meta(|meta| {
        let Some(option) = meta.path.get_ident() else {
            return Err(meta.error(
                "unknown value option; expected from, try_from, from_str, error, as_ref, or into_inner",
            ));
        };
        let option = option.to_string();
        if !matches!(
            option.as_str(),
            "from" | "try_from" | "from_str" | "error" | "as_ref" | "into_inner"
        ) {
            return Err(meta.error(
                "unknown value option; expected from, try_from, from_str, error, as_ref, or into_inner",
            ));
        }
        if !seen.insert(option.clone()) {
            return Err(meta.error(format!("duplicate value `{option}` option")));
        }
        match option.as_str() {
            "from" => {
                reject_flag_value(&meta, "from")?;
                options.from = Some(meta.path.span());
            }
            "into_inner" => {
                reject_flag_value(&meta, "into_inner")?;
                options.into_inner = Some(meta.path.span());
            }
            "try_from" => options.try_from = Some(parse_function_path(&meta, "try_from")?),
            "from_str" => options.from_str = Some(parse_function_path(&meta, "from_str")?),
            "error" => options.error = Some(meta.value()?.parse()?),
            "as_ref" => {
                if meta.input.peek(Token![=]) {
                    return Err(meta.error("expected as_ref or as_ref(deref)"));
                }
                let mut view = View::Exact;
                if meta.input.peek(syn::token::Paren) {
                    let lookahead = meta.input.fork();
                    let content;
                    ::syn::parenthesized!(content in lookahead);
                    if content.is_empty() {
                        return Err(meta.error("expected as_ref or as_ref(deref)"));
                    }
                    let mut deref = false;
                    meta.parse_nested_meta(|nested| {
                        if !nested.path.is_ident("deref") {
                            return Err(nested.error("unknown as_ref option; expected deref"));
                        }
                        if deref {
                            return Err(nested.error("duplicate as_ref `deref` option"));
                        }
                        reject_flag_value(&nested, "deref")?;
                        deref = true;
                        Ok(())
                    })?;
                    if !deref {
                        return Err(meta.error("expected as_ref or as_ref(deref)"));
                    }
                    view = View::Deref;
                }
                options.as_ref = Some(view);
            }
            _ => unreachable!("known option"),
        }
        Ok(())
    })?;

    if options.from.is_some() && options.try_from.is_some() {
        return Err(Error::new_spanned(
            attribute,
            "value from and try_from cannot be combined",
        ));
    }
    let fallible = options.try_from.is_some() || options.from_str.is_some();
    if fallible && options.error.is_none() {
        return Err(Error::new_spanned(
            attribute,
            "value try_from and from_str require error = Type",
        ));
    }
    if !fallible && options.error.is_some() {
        return Err(Error::new_spanned(
            attribute,
            "value error requires try_from or from_str",
        ));
    }
    if options.from.is_none()
        && !fallible
        && options.as_ref.is_none()
        && options.into_inner.is_none()
    {
        return Err(Error::new_spanned(
            attribute,
            "select at least one value operation: from, try_from, from_str, as_ref, or into_inner",
        ));
    }
    Ok(options)
}

pub(super) fn parse_function_path(
    meta: &syn::meta::ParseNestedMeta<'_>,
    option: &str,
) -> syn::Result<ExprPath> {
    let expression: Expr = meta.value()?.parse()?;
    if let Expr::Path(path) = expression {
        Ok(path)
    } else {
        Err(Error::new_spanned(
            expression,
            format!("value {option} requires a function path, such as Self::new"),
        ))
    }
}

pub(super) fn reject_flag_value(
    meta: &syn::meta::ParseNestedMeta<'_>,
    option: &str,
) -> syn::Result<()> {
    if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
        return Err(meta.error(format!("value `{option}` does not take a value")));
    }
    Ok(())
}

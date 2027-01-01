use super::*;

pub(super) fn parse_case<'a>(
    variant: Option<&'a Ident>,
    fields: &'a Fields,
    attributes: &[Attribute],
) -> syn::Result<Case<'a>> {
    let transparent = formatting::is_transparent(attributes, "error")?;
    let mut source = None;
    let mut from = None;
    for (index, field) in fields.iter().enumerate() {
        let source_attribute = single_attribute(field, "source")?;
        let source_mode = source_attribute.map(parse_source).transpose()?;
        let from_attribute = single_attribute(field, "from")?;
        let mut from_is_source = false;
        if let Some(attribute) = from_attribute {
            let no_source = parse_from(attribute)?;
            if fields.len() != 1 {
                return Err(Error::new_spanned(
                    attribute,
                    "#[from] requires exactly one field; it does not invent values for other fields",
                ));
            }
            if no_source && source_attribute.is_some() {
                return Err(Error::new_spanned(
                    attribute,
                    "#[from(no_source)] cannot be combined with #[source] or #[source(deref)]",
                ));
            }
            if no_source && transparent {
                return Err(Error::new_spanned(
                    attribute,
                    "#[from(no_source)] cannot be combined with #[error(transparent)]",
                ));
            }
            from = Some(index);
            from_is_source = !no_source;
        }
        if let Some(mode) = source_mode.or(from_is_source.then_some(SourceMode::Direct)) {
            if source.is_some() {
                return Err(Error::new_spanned(
                    source_attribute.or(from_attribute).expect("source marker"),
                    "an error struct or variant can expose only one source field",
                ));
            }
            source = Some(Source { field: index, mode });
        }
    }
    if transparent && source.is_none() {
        // Formatting has checked the exactly-one-field transparent shape.
        source = Some(Source {
            field: 0,
            mode: SourceMode::Direct,
        });
    }
    Ok(Case {
        variant,
        fields,
        transparent,
        source,
        from,
    })
}

fn parse_from(attribute: &Attribute) -> syn::Result<bool> {
    const EXPECTED: &str = "expected #[from] without arguments or #[from(no_source)]";
    match &attribute.meta {
        Meta::Path(_) => return Ok(false),
        Meta::List(list) if matches!(list.delimiter, ::syn::MacroDelimiter::Paren(_)) => {}
        _ => return Err(Error::new_spanned(attribute, EXPECTED)),
    }
    let mut no_source = false;
    attribute.parse_nested_meta(|meta| {
        if !meta.path.is_ident("no_source") {
            return Err(meta.error(EXPECTED));
        }
        if no_source {
            return Err(meta.error("duplicate from `no_source` option"));
        }
        if meta.input.peek(::syn::Token![=]) || meta.input.peek(syn::token::Paren) {
            return Err(meta.error("`no_source` is a flag and takes no value"));
        }
        no_source = true;
        Ok(())
    })?;
    if !no_source {
        return Err(Error::new_spanned(attribute, EXPECTED));
    }
    Ok(no_source)
}

pub(super) fn reject_misplaced_helpers(attributes: &[Attribute]) -> syn::Result<()> {
    for attribute in attributes {
        if attribute.path().is_ident("source") || attribute.path().is_ident("from") {
            return Err(Error::new_spanned(
                attribute,
                "put #[source] and #[from] on individual error fields",
            ));
        }
    }
    Ok(())
}

pub(super) fn single_attribute<'a>(
    field: &'a Field,
    name: &str,
) -> syn::Result<Option<&'a Attribute>> {
    let mut attributes = field.attrs.iter().filter(|attr| attr.path().is_ident(name));
    let Some(attribute) = attributes.next() else {
        return Ok(None);
    };
    if let Some(duplicate) = attributes.next() {
        let mut error =
            Error::new_spanned(duplicate, format!("use one #[{name}] attribute per field"));
        error.combine(Error::new_spanned(
            attribute,
            format!("the first #[{name}] is here"),
        ));
        return Err(error);
    }
    Ok(Some(attribute))
}

pub(super) fn parse_source(attribute: &Attribute) -> syn::Result<SourceMode> {
    match &attribute.meta {
        Meta::Path(_) => return Ok(SourceMode::Direct),
        Meta::List(_) => {}
        Meta::NameValue(_) => {
            return Err(Error::new_spanned(
                attribute,
                "expected #[source] or #[source(deref)]",
            ));
        }
    }
    let mut deref = false;
    attribute.parse_nested_meta(|meta| {
        if !meta.path.is_ident("deref") {
            return Err(meta.error("unknown source option; expected `deref`"));
        }
        if deref {
            return Err(meta.error("duplicate source `deref` option"));
        }
        if meta.input.peek(::syn::Token![=]) || meta.input.peek(syn::token::Paren) {
            return Err(meta.error("source `deref` does not take a value"));
        }
        deref = true;
        Ok(())
    })?;
    if !deref {
        return Err(Error::new_spanned(
            attribute,
            "expected #[source] or #[source(deref)]",
        ));
    }
    Ok(SourceMode::Deref)
}

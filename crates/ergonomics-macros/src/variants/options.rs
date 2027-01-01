use super::*;

pub(super) fn variant_options(variant: &Variant) -> syn::Result<Option<Options>> {
    let mut attributes = variant
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("variant"));
    let Some(attribute) = attributes.next() else {
        return Ok(None);
    };
    if let Some(duplicate) = attributes.next() {
        let mut error = Error::new_spanned(
            duplicate,
            "use one #[variant(...)] attribute per selected variant",
        );
        error.combine(Error::new_spanned(
            attribute,
            "the first #[variant] is here",
        ));
        return Err(error);
    }

    let mut options = Options::default();
    match &attribute.meta {
        Meta::Path(_) => return Err(missing_operations(attribute)),
        Meta::List(_) => {}
        Meta::NameValue(_) => {
            return Err(Error::new_spanned(
                attribute,
                "expected #[variant(is, as_ref, try_into)] with one or more operations",
            ));
        }
    }
    attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("name") {
            if options.name.is_some() {
                return Err(meta.error("duplicate variant `name` option"));
            }
            options.name = Some(meta.value()?.parse::<Ident>()?);
            return Ok(());
        }
        let destination = if meta.path.is_ident("is") {
            &mut options.predicate
        } else if meta.path.is_ident("as_ref") {
            &mut options.borrowed
        } else if meta.path.is_ident("try_into") {
            &mut options.owned
        } else {
            return Err(
                meta.error("unknown variant option; expected is, as_ref, try_into, or name")
            );
        };
        let ident = &meta.path.segments[0].ident;
        if destination.is_some() {
            return Err(meta.error(format!("duplicate variant operation `{ident}`")));
        }
        if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
            return Err(meta.error(format!("variant `{ident}` is a flag and takes no value")));
        }
        *destination = Some(ident.span());
        Ok(())
    })?;
    if options.predicate.is_none() && options.borrowed.is_none() && options.owned.is_none() {
        return Err(missing_operations(attribute));
    }
    Ok(Some(options))
}

pub(super) fn missing_operations(attribute: &Attribute) -> Error {
    Error::new_spanned(
        attribute,
        "select at least one variant operation: is, as_ref, or try_into",
    )
}

pub(super) fn reject_conditional(variant: &Variant) -> syn::Result<()> {
    for attribute in variant
        .attrs
        .iter()
        .chain(variant.fields.iter().flat_map(|field| &field.attrs))
    {
        if attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr") {
            return Err(Error::new_spanned(
                attribute,
                "Variants does not yet support conditional attributes on selected variants or payload fields",
            ));
        }
    }
    Ok(())
}

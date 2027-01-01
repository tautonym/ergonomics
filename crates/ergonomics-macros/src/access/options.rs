use super::*;

pub(super) fn single_attribute<'a>(
    field: &'a Field,
    name: &str,
) -> syn::Result<Option<&'a Attribute>> {
    let mut attributes = field.attrs.iter().filter(|attr| attr.path().is_ident(name));
    let Some(attribute) = attributes.next() else {
        return Ok(None);
    };
    if let Some(duplicate) = attributes.next() {
        let mut error = Error::new_spanned(
            duplicate,
            format!("use one #[{name}(...)] attribute per selected field"),
        );
        error.combine(Error::new_spanned(
            attribute,
            format!("the first #[{name}] is here"),
        ));
        return Err(error);
    }
    Ok(Some(attribute))
}

pub(super) fn parse_getter(attribute: &Attribute) -> syn::Result<Getter> {
    match &attribute.meta {
        Meta::Path(_) => return Ok(Getter::default()),
        Meta::List(_) => {}
        Meta::NameValue(_) => {
            return Err(Error::new_spanned(
                attribute,
                "expected #[get] or #[get(name = method_name, copy)] with at most one mode",
            ));
        }
    }
    let mut getter = Getter::default();
    let mut selected_mode: Option<(GetterMode, Span)> = None;
    attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("name") {
            if getter.name.is_some() {
                return Err(meta.error("duplicate get `name` option"));
            }
            getter.name = Some(meta.value()?.parse::<Ident>()?);
            return Ok(());
        }
        if meta.path.is_ident("vis") {
            return visibility::parse(&meta, &mut getter.visibility, "get");
        }
        if meta.path.is_ident("const_fn") {
            if getter.const_fn.is_some() {
                return Err(meta.error("duplicate get `const_fn` option"));
            }
            reject_flag_value(&meta, "const_fn")?;
            getter.const_fn = Some(meta.path.segments[0].ident.span());
            return Ok(());
        }
        if meta.path.is_ident("receiver") {
            if getter.receiver.is_some() {
                return Err(meta.error("duplicate get `receiver` option"));
            }
            if !meta.input.peek(Token![=]) {
                return Err(meta.error("expected `receiver = self`"));
            }
            let value = meta.value()?;
            if !value.peek(Token![self]) {
                return Err(value.error("get `receiver` must be `self`; omit it for `&self`"));
            }
            let receiver = value.parse::<Token![self]>()?;
            if !value.is_empty() && !value.peek(Token![,]) {
                return Err(value.error("get `receiver` must be `self`; omit it for `&self`"));
            }
            getter.receiver = Some(receiver.span);
            return Ok(());
        }
        let mode = if meta.path.is_ident("copy") {
            GetterMode::Copy
        } else if meta.path.is_ident("clone") {
            GetterMode::Clone
        } else if meta.path.is_ident("deref") {
            GetterMode::Deref
        } else if meta.path.is_ident("option_ref") {
            GetterMode::OptionRef
        } else if meta.path.is_ident("option_deref") {
            GetterMode::OptionDeref
        } else {
            return Err(
                meta.error("unknown get option; expected `name`, `copy`, `clone`, or `deref`; optional views are `option_ref` and `option_deref`; optional qualifiers are `const_fn`, `receiver`, and `vis`")
            );
        };
        let ident = &meta.path.segments[0].ident;
        reject_flag_value(&meta, &ident.to_string())?;
        if let Some((previous_mode, previous_span)) = selected_mode {
            if mode == previous_mode {
                return Err(meta.error(format!("duplicate getter mode `{ident}`")));
            }
            let mut error = meta.error(
                "getter modes cannot be combined; choose one of `copy`, `clone`, or `deref`, or an optional view mode (`option_ref` or `option_deref`)",
            );
            error.combine(Error::new(previous_span, "the first getter mode is here"));
            return Err(error);
        }
        selected_mode = Some((mode, ident.span()));
        getter.mode = mode;
        Ok(())
    })?;
    if let Some(span) = getter.const_fn {
        if !matches!(getter.mode, GetterMode::Borrow | GetterMode::Copy) {
            return Err(Error::new(
                span,
                "`const_fn` requires an exact borrow or `copy` getter",
            ));
        }
    }
    if let Some(span) = getter.receiver {
        if getter.mode != GetterMode::Copy {
            return Err(Error::new(
                span,
                "`receiver = self` requires a `copy` getter",
            ));
        }
    }
    Ok(getter)
}

pub(super) fn parse_projection(attribute: &Attribute) -> syn::Result<Projection> {
    match &attribute.meta {
        Meta::Path(_) => return Ok(Projection::default()),
        Meta::List(_) => {}
        Meta::NameValue(_) => {
            return Err(Error::new_spanned(
                attribute,
                "expected #[into] or #[into(name = method_name)]",
            ));
        }
    }
    let mut projection = Projection::default();
    attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("vis") {
            return visibility::parse(&meta, &mut projection.visibility, "into");
        }
        if !meta.path.is_ident("name") {
            return Err(meta.error("unknown into option; expected `name` or `vis`"));
        }
        if projection.name.is_some() {
            return Err(meta.error("duplicate into `name` option"));
        }
        projection.name = Some(meta.value()?.parse::<Ident>()?);
        Ok(())
    })?;
    Ok(projection)
}

pub(super) fn reject_flag_value(
    meta: &syn::meta::ParseNestedMeta<'_>,
    name: &str,
) -> syn::Result<()> {
    if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
        return Err(meta.error(format!("`{name}` is a flag and takes no value")));
    }
    Ok(())
}

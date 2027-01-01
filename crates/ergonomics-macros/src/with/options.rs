use super::*;

pub(super) fn field_options(field: &Field) -> syn::Result<Option<Options>> {
    let mut attributes = field
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("with"));
    let Some(attribute) = attributes.next() else {
        return Ok(None);
    };
    if let Some(duplicate) = attributes.next() {
        let mut error = Error::new_spanned(
            duplicate,
            "use one #[with(...)] attribute per selected field",
        );
        error.combine(Error::new_spanned(attribute, "the first #[with] is here"));
        return Err(error);
    }

    let mut options = Options::default();
    match &attribute.meta {
        Meta::Path(_) => return Ok(Some(options)),
        Meta::List(_) => {}
        Meta::NameValue(_) => {
            return Err(Error::new_spanned(
                attribute,
                "expected #[with] or #[with(name = method_name, some, into, const_fn)]; checked methods use validate = path and error = ErrorType",
            ));
        }
    }

    attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("name") {
            if options.name.is_some() {
                return Err(meta.error("duplicate `name` option"));
            }
            options.name = Some(meta.value()?.parse::<Ident>()?);
        } else if meta.path.is_ident("into") {
            if options.into.is_some() {
                return Err(meta.error("duplicate `into` option"));
            }
            reject_flag_value(&meta, "into")?;
            options.into = Some(meta.path.segments[0].ident.span());
        } else if meta.path.is_ident("some") {
            if options.some.is_some() {
                return Err(meta.error("duplicate `some` option"));
            }
            reject_flag_value(&meta, "some")?;
            options.some = Some(meta.path.segments[0].ident.span());
        } else if meta.path.is_ident("const_fn") {
            if options.const_fn.is_some() {
                return Err(meta.error("duplicate `const_fn` option"));
            }
            reject_flag_value(&meta, "const_fn")?;
            options.const_fn = Some(meta.path.segments[0].ident.span());
        } else if meta.path.is_ident("validate") || meta.path.is_ident("validate_with_owner") {
            let (selection, name) = if meta.path.is_ident("validate_with_owner") {
                (&mut options.validate_with_owner, "validate_with_owner")
            } else {
                (&mut options.validate, "validate")
            };
            if selection.is_some() {
                return Err(meta.error(format!("duplicate `{name}` option")));
            }
            let expression: syn::Expr = meta.value()?.parse()?;
            let syn::Expr::Path(path) = expression else {
                return Err(Error::new_spanned(
                    expression,
                    "With validator requires an attribute-free function path",
                ));
            };
            if !path.attrs.is_empty() {
                return Err(Error::new_spanned(
                    path,
                    "With validator requires an attribute-free function path",
                ));
            }
            *selection = Some(path);
        } else if meta.path.is_ident("error") {
            if options.error.is_some() {
                return Err(meta.error("duplicate `error` option"));
            }
            options.error = Some(meta.value()?.parse()?);
        } else {
            return Err(
                meta.error("unknown With option; expected `name`, `into`, `some`, or `const_fn`; checked methods also accept `validate` and `error`; use `validate_with_owner` instead of `validate` to inspect the owner")
            );
        }
        Ok(())
    })?;

    if let (Some(const_span), Some(into_span)) = (options.const_fn, options.into) {
        let mut error = Error::new(const_span, "`const_fn` cannot be combined with `into`");
        error.combine(Error::new(into_span, "Into conversion is requested here"));
        return Err(error);
    }

    if let (Some(value), Some(owner)) = (&options.validate, &options.validate_with_owner) {
        let mut error = Error::new_spanned(
            owner,
            "With accepts only one of `validate` or `validate_with_owner`",
        );
        error.combine(Error::new_spanned(
            value,
            "value-only validation is requested here",
        ));
        return Err(error);
    }

    let validator = options
        .validate
        .as_ref()
        .or(options.validate_with_owner.as_ref());
    if validator.is_some() != options.error.is_some() {
        let message = if options.validate_with_owner.is_some() {
            "With requires `validate_with_owner = path` and `error = ErrorType` together"
        } else {
            "With requires `validate = path` and `error = ErrorType` together"
        };
        return Err(Error::new_spanned(attribute, message));
    }
    if let (Some(span), Some(validate)) = (options.const_fn, validator) {
        let message = if options.validate_with_owner.is_some() {
            "`const_fn` cannot be combined with `validate_with_owner`"
        } else {
            "`const_fn` cannot be combined with `validate`"
        };
        let mut error = Error::new(span, message);
        error.combine(Error::new_spanned(validate, "validation is requested here"));
        return Err(error);
    }

    Ok(Some(options))
}

pub(super) fn reject_generic_helpers(input: &DeriveInput) -> syn::Result<()> {
    for parameter in &input.generics.params {
        let attributes = match parameter {
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
            GenericParam::Lifetime(parameter) => &parameter.attrs,
        };
        if let Some(attribute) = attributes.iter().find(|attr| attr.path().is_ident("with")) {
            return Err(Error::new_spanned(
                attribute,
                "put #[with] on each field that should receive a replacement method",
            ));
        }
    }
    Ok(())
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

/// Recognize syntax rather than attempting to resolve paths or type aliases.
pub(super) fn option_inner(ty: &Type) -> Option<&Type> {
    let path = match ty {
        Type::Path(path) if path.qself.is_none() => &path.path,
        Type::Paren(paren) => return option_inner(&paren.elem),
        Type::Group(group) => return option_inner(&group.elem),
        _ => return None,
    };
    let segments: Vec<_> = path.segments.iter().collect();
    let names: Vec<_> = segments
        .iter()
        .map(|segment| segment.ident.unraw().to_string())
        .collect();
    let supported_path = names == ["Option"]
        || names == ["core", "option", "Option"]
        || names == ["std", "option", "Option"];
    if !supported_path
        || segments[..segments.len().saturating_sub(1)]
            .iter()
            .any(|segment| !matches!(segment.arguments, PathArguments::None))
    {
        return None;
    }
    let PathArguments::AngleBracketed(arguments) = &segments.last()?.arguments else {
        return None;
    };
    if arguments.args.len() != 1 {
        return None;
    }
    match arguments.args.first()? {
        GenericArgument::Type(inner) => Some(inner),
        _ => None,
    }
}

pub(super) fn reject_packed(attributes: &[Attribute]) -> syn::Result<()> {
    for attribute in attributes
        .iter()
        .filter(|attr| attr.path().is_ident("repr"))
    {
        let values = attribute.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
        for value in values {
            if value.path().is_ident("packed") {
                return Err(Error::new_spanned(
                    value,
                    "With does not support #[repr(packed)] structs",
                ));
            }
        }
    }
    Ok(())
}

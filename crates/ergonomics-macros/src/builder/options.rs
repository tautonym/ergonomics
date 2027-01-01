use super::*;

pub(super) fn validate_container(input: &DeriveInput) -> syn::Result<()> {
    for attr in &input.attrs {
        if attr.path().is_ident("builder") {
            return Err(syn::Error::new_spanned(
                attr,
                "Builder options belong on fields in this release",
            ));
        }
        if attr.path().is_ident("repr") {
            let values = attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
            for value in values {
                if value.path().is_ident("packed") {
                    return Err(syn::Error::new_spanned(
                        value,
                        "Builder does not support packed representations",
                    ));
                }
            }
        }
    }
    Ok(())
}

pub(super) fn parse_field(
    field: &Field,
    normalizer: &mut NormalizeSelf,
    callable: Option<opaque::Callable>,
) -> syn::Result<InputField> {
    let mut options = parse_field_options(field)?;
    let mut ty = field.ty.clone();
    normalizer.visit_type_mut(&mut ty);
    let opaque = opaque::field(&ty, &options, callable)?;
    let inner = option_inner(&ty).cloned();
    if inner.is_some() && options.required.is_some() && options.into.is_some() {
        return Err(syn::Error::new(
            options.into.unwrap_or(field.span()),
            "a required Option uses its exact Option type and cannot enable into",
        ));
    }
    if let Some(DefaultValue::Expression(expression)) = &mut options.default {
        normalizer.visit_expr_mut(expression);
    }
    let optional_inner = if options.required.is_some() {
        None
    } else {
        inner
    };
    if options.default.is_none() && optional_inner.is_some() {
        options.default = Some(DefaultValue::Optional);
    }

    Ok(InputField {
        ident: field
            .ident
            .clone()
            .ok_or_else(|| syn::Error::new_spanned(field, "expected a named field"))?,
        ty,
        opaque,
        optional_inner,
        default: options.default,
        into: options.into.is_some(),
        docs: field
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("doc"))
            .cloned()
            .collect(),
        span: field.span(),
    })
}

pub(super) fn parse_field_options(field: &Field) -> syn::Result<FieldOptions> {
    let mut options = FieldOptions::default();
    for attr in &field.attrs {
        if attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr") {
            return Err(syn::Error::new_spanned(
                attr,
                "field-level cfg and cfg_attr are not supported by Builder; gate the entire type instead",
            ));
        }
        if !attr.path().is_ident("builder") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("default") {
                if options.default.is_some() {
                    return Err(meta.error("duplicate builder default"));
                }
                options.default_span = Some(meta.path.span());
                options.default = Some(if meta.input.peek(Token![=]) {
                    DefaultValue::Expression(meta.value()?.parse()?)
                } else {
                    require_flag(&meta, "default")?;
                    DefaultValue::Trait
                });
                return Ok(());
            }
            if meta.path.is_ident("into") {
                if options.into.is_some() {
                    return Err(meta.error("duplicate builder into"));
                }
                require_flag(&meta, "into")?;
                options.into = Some(meta.path.span());
                return Ok(());
            }
            if meta.path.is_ident("required") {
                if options.required.is_some() {
                    return Err(meta.error("duplicate builder required"));
                }
                require_flag(&meta, "required")?;
                options.required = Some(meta.path.span());
                return Ok(());
            }
            Err(meta.error("unknown builder option; expected default, into, or required"))
        })?;
    }
    if options.required.is_some() && options.default.is_some() {
        return Err(syn::Error::new(
            options.default_span.unwrap_or(field.span()),
            "builder required and default cannot be combined",
        ));
    }
    Ok(options)
}

pub(super) fn require_flag(meta: &syn::meta::ParseNestedMeta<'_>, name: &str) -> syn::Result<()> {
    if !meta.input.is_empty() && !meta.input.peek(Token![,]) {
        return Err(meta.error(format!(
            "{name} is a flag here; use {name} without arguments"
        )));
    }
    Ok(())
}

pub(super) fn option_inner(ty: &Type) -> Option<&Type> {
    let ty = match ty {
        Type::Path(path) if path.qself.is_none() => path,
        Type::Paren(paren) => return option_inner(&paren.elem),
        Type::Group(group) => return option_inner(&group.elem),
        _ => return None,
    };
    let segments = ty.path.segments.iter().collect::<Vec<_>>();
    let recognized = match segments.as_slice() {
        [option] => ty.path.leading_colon.is_none() && option.ident == "Option",
        [root, module, option] => {
            (root.ident == "core" || root.ident == "std")
                && module.ident == "option"
                && option.ident == "Option"
                && matches!(root.arguments, PathArguments::None)
                && matches!(module.arguments, PathArguments::None)
        }
        _ => false,
    };
    if !recognized {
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

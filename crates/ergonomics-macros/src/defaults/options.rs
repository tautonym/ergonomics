use super::*;

pub(super) fn selected_fields(input: &DeriveInput) -> syn::Result<(TokenStream, &Fields)> {
    match &input.data {
        Data::Struct(data) => Ok((quote!(Self), &data.fields)),
        Data::Enum(data) => {
            let mut selected = None;
            for variant in &data.variants {
                let Some(attribute) = one_attribute(
                    &variant.attrs,
                    "use one #[default] attribute on an enum variant",
                )?
                else {
                    continue;
                };
                if !matches!(attribute.meta, Meta::Path(_)) {
                    return Err(Error::new_spanned(
                        attribute,
                        "select an enum variant with bare #[default]; put #[default(expression)] on its fields",
                    ));
                }
                if let Some((_, first)) = selected {
                    let mut error =
                        Error::new_spanned(attribute, "select exactly one #[default] enum variant");
                    error.combine(Error::new_spanned(
                        first,
                        "the first default variant is here",
                    ));
                    return Err(error);
                }
                selected = Some((variant, attribute));
            }
            let Some((selected, _)) = selected else {
                return Err(Error::new_spanned(
                    &input.ident,
                    "Default on an enum requires exactly one #[default] variant",
                ));
            };
            // An annotation on an unselected payload would never run. Reject
            // it instead of leaving a silently ignored construction policy.
            for variant in &data.variants {
                if variant.ident == selected.ident {
                    continue;
                }
                for field in &variant.fields {
                    if let Some(attribute) = field
                        .attrs
                        .iter()
                        .find(|attribute| attribute.path().is_ident("default"))
                    {
                        return Err(Error::new_spanned(
                            attribute,
                            "#[default(expression)] is only supported on fields of the selected #[default] enum variant",
                        ));
                    }
                }
            }
            let name = &selected.ident;
            Ok((quote!(Self::#name), &selected.fields))
        }
        Data::Union(_) => unreachable!("validated struct or enum"),
    }
}

pub(super) fn field_initializer(field: &Field) -> syn::Result<Option<Expr>> {
    let Some(attribute) = one_attribute(
        &field.attrs,
        "use one #[default(expression)] attribute per field",
    )?
    else {
        return Ok(None);
    };
    if !matches!(attribute.meta, Meta::List(_)) {
        return Err(Error::new_spanned(
            attribute,
            "expected #[default(expression)] on a field; omit the attribute to use the field type's Default",
        ));
    }
    attribute
        .parse_args::<FieldInitializer>()
        .map(|initializer| Some(initializer.0))
}

struct FieldInitializer(Expr);

impl Parse for FieldInitializer {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        if input.is_empty() {
            return Err(input.error(
                "empty #[default(...)] field attribute; provide one expression or omit the attribute",
            ));
        }
        let expression = input.parse()?;
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        if !input.is_empty() {
            return Err(
                input.error("expected one default expression; wrap tuple values in parentheses")
            );
        }
        Ok(Self(expression))
    }
}

#[derive(Default)]
pub(super) struct ContainerOptions {
    pub bounds: Option<Vec<WherePredicate>>,
    pub builder: Option<proc_macro2::Span>,
}

pub(super) fn container_options(input: &DeriveInput) -> syn::Result<ContainerOptions> {
    let Some(attribute) =
        one_attribute(&input.attrs, "use one #[default(...)] attribute per type")?
    else {
        return Ok(ContainerOptions::default());
    };
    if !matches!(attribute.meta, Meta::List(_)) {
        return Err(Error::new_spanned(
            attribute,
            "expected #[default(bound(...))] with Rust where predicates on a type",
        ));
    }

    let mut options = ContainerOptions::default();
    attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("builder") {
            if options.builder.is_some() {
                return Err(meta.error("duplicate default builder option"));
            }
            if !meta.input.is_empty() && !meta.input.peek(Token![,]) {
                return Err(
                    meta.error("builder is a flag; use #[default(builder)] without arguments")
                );
            }
            options.builder = Some(meta.path.span());
            return Ok(());
        }
        if !meta.path.is_ident("bound") {
            return Err(meta.error("unknown default option; expected bound(...)"));
        }
        if options.bounds.is_some() {
            return Err(meta.error("duplicate default bound option"));
        }
        if !meta.input.peek(syn::token::Paren) {
            return Err(meta
                .error("expected bound(predicate, ...); use bound() for no inferred predicates"));
        }
        let content;
        parenthesized!(content in meta.input);
        let predicates = content.parse_terminated(WherePredicate::parse, Token![,])?;
        options.bounds = Some(predicates.into_iter().collect());
        Ok(())
    })?;
    if options.bounds.is_none() && options.builder.is_none() {
        return Err(Error::new_spanned(
            attribute,
            "empty #[default(...)] type attribute; use #[default(bound())] for no inferred predicates, or omit the attribute",
        ));
    }
    Ok(options)
}

pub(super) fn one_attribute<'a>(
    attributes: &'a [Attribute],
    message: &str,
) -> syn::Result<Option<&'a Attribute>> {
    let mut attributes = attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("default"));
    let first = attributes.next();
    if let Some(duplicate) = attributes.next() {
        let mut error = Error::new_spanned(duplicate, message);
        error.combine(Error::new_spanned(
            first.expect("a duplicate has a first attribute"),
            "the first #[default] attribute is here",
        ));
        return Err(error);
    }
    Ok(first)
}

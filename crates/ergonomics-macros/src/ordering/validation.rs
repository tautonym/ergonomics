use super::*;

pub(super) fn bound_override(
    input: &DeriveInput,
    selected: OrderingTrait,
) -> syn::Result<Option<Vec<WherePredicate>>> {
    let helper = selected.helper();
    let mut attributes = input
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident(helper));
    let Some(attribute) = attributes.next() else {
        return Ok(None);
    };
    if let Some(duplicate) = attributes.next() {
        let mut error = Error::new_spanned(
            duplicate,
            format!("use one #[{helper}(...)] attribute per type"),
        );
        error.combine(Error::new_spanned(
            attribute,
            format!("the first #[{helper}] is here"),
        ));
        return Err(error);
    }
    if !matches!(attribute.meta, Meta::List(_)) {
        return Err(Error::new_spanned(
            attribute,
            format!("expected #[{helper}(bound(...))] with Rust where predicates"),
        ));
    }

    let mut bounds = None;
    attribute.parse_nested_meta(|meta| {
        if !meta.path.is_ident("bound") {
            return Err(meta.error(format!("unknown {helper} option; expected bound(...)")));
        }
        if bounds.is_some() {
            return Err(meta.error(format!("duplicate {helper} bound option")));
        }
        if !meta.input.peek(syn::token::Paren) {
            return Err(meta
                .error("expected bound(predicate, ...); use bound() for no inferred predicates"));
        }
        let content;
        parenthesized!(content in meta.input);
        let predicates = content.parse_terminated(WherePredicate::parse, Token![,])?;
        bounds = Some(predicates.into_iter().collect());
        Ok(())
    })?;
    if bounds.is_none() {
        return Err(Error::new_spanned(
            attribute,
            format!(
                "empty #[{helper}(...)] attribute; use #[{helper}(bound())] for no inferred predicates, or omit the attribute"
            ),
        ));
    }
    Ok(bounds)
}

pub(super) fn validate_shape(input: &DeriveInput, selected: OrderingTrait) -> syn::Result<()> {
    let name = selected.name();
    let helper = selected.helper();
    let reject_nested = |attributes: &[Attribute]| -> syn::Result<()> {
        if let Some(attribute) = attributes
            .iter()
            .find(|attribute| attribute.path().is_ident(helper))
        {
            return Err(Error::new_spanned(
                attribute,
                format!(
                    "put #[{helper}(...)] on the type, not on fields, variants, or generic parameters"
                ),
            ));
        }
        if let Some(attribute) = attributes.iter().find(|attribute| {
            attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr")
        }) {
            return Err(Error::new_spanned(
                attribute,
                format!(
                    "{name} does not support remaining conditional attributes on fields, variants, or generic parameters"
                ),
            ));
        }
        Ok(())
    };

    for parameter in &input.generics.params {
        reject_nested(match parameter {
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
        })?;
    }
    for field in all_fields(input) {
        reject_nested(&field.attrs)?;
    }
    match &input.data {
        Data::Enum(data) => {
            for variant in &data.variants {
                reject_nested(&variant.attrs)?;
                if let Some((_, expression)) = &variant.discriminant {
                    validate_discriminant_expression(expression, selected)?;
                }
            }
        }
        Data::Union(_) => {
            return Err(Error::new_spanned(
                &input.ident,
                format!("{name} supports structs and enums, not unions"),
            ));
        }
        Data::Struct(_) => {}
    }
    for attribute in input
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("repr"))
    {
        let representations =
            attribute.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
        if let Some(packed) = representations
            .iter()
            .find(|representation| representation.path().is_ident("packed"))
        {
            return Err(Error::new_spanned(
                packed,
                format!("{name} does not support #[repr(packed)] types"),
            ));
        }
    }
    Ok(())
}

pub(super) fn validate_discriminant_expression(
    expression: &syn::Expr,
    selected: OrderingTrait,
) -> syn::Result<()> {
    struct ReplaySyntax {
        unsupported: Option<Span>,
    }
    impl VisitMut for ReplaySyntax {
        fn visit_macro_mut(&mut self, node: &mut syn::Macro) {
            self.unsupported.get_or_insert(node.span());
        }

        fn visit_attribute_mut(&mut self, node: &mut Attribute) {
            self.unsupported.get_or_insert(node.span());
        }

        fn visit_expr_mut(&mut self, node: &mut syn::Expr) {
            if matches!(node, syn::Expr::Verbatim(_)) {
                self.unsupported.get_or_insert(node.span());
            } else {
                visit_mut::visit_expr_mut(self, node);
            }
        }
    }
    // The generated discriminant maps replay constant expressions. An opaque
    // macro can expand differently on each invocation; active attributes on a
    // local item can do the same. Reject these even inside nested blocks/types
    // rather than silently inventing a different order. Moving the expression
    // to a named constant makes Rust evaluate that one definition instead.
    let mut syntax = ReplaySyntax { unsupported: None };
    syntax.visit_expr_mut(&mut expression.clone());
    if let Some(span) = syntax.unsupported {
        return Err(Error::new(
            span,
            format!(
                "{} cannot replay macros, attributes, or unparsed tokens in enum discriminants; move the expression into a named constant and reference it",
                selected.name(),
            ),
        ));
    }
    Ok(())
}

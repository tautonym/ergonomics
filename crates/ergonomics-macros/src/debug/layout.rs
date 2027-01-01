use super::{label, FieldOptions, FieldPolicy, Shapes};
use std::collections::HashMap;
use syn::{DeriveInput, Error, Field, Fields, LitStr};

pub(super) fn validate_field(field: &Field, options: &FieldOptions) -> syn::Result<()> {
    if options.unquoted && !matches!(options.policy, FieldPolicy::Redact(_)) {
        return Err(Error::new_spanned(
            field,
            "Debug unquoted requires redact or redact = \"literal\"",
        ));
    }
    if options.flatten.is_some() {
        if options.rename.is_some() {
            return Err(Error::new_spanned(
                field,
                "Debug flatten cannot be combined with rename",
            ));
        }
        if !matches!(options.policy, FieldPolicy::Summary(_)) {
            return Err(Error::new_spanned(
                field,
                "Debug flatten requires summary = path",
            ));
        }
        let mut seen = HashMap::new();
        for member in options.flatten.iter().flatten() {
            let label = label(member);
            if let Some(previous) = seen.insert(label.value(), label.span()) {
                let mut error = Error::new_spanned(member, "duplicate Debug flattened member");
                error.combine(Error::new(previous, "the first selection is here"));
                return Err(error);
            }
        }
    }
    if let Some(rename) = &options.rename {
        if field.ident.is_none() || matches!(options.policy, FieldPolicy::Skip | FieldPolicy::Omit)
        {
            return Err(Error::new_spanned(
                rename,
                "Debug rename requires a named output field",
            ));
        }
    }
    Ok(())
}

pub(super) fn validate(
    input: &DeriveInput,
    shapes: &Shapes<'_>,
    options: &[FieldOptions],
    non_exhaustive: bool,
    named: bool,
) -> syn::Result<()> {
    let fields: Vec<_> = shapes.native().collect();
    if non_exhaustive && fields.iter().all(|fields| matches!(fields, Fields::Unit)) {
        return Err(Error::new_spanned(
            &input.ident,
            "Debug non_exhaustive requires a named or tuple shape using native field formatting",
        ));
    }
    if named
        && !fields
            .iter()
            .any(|fields| matches!(fields, Fields::Unnamed(_)))
    {
        return Err(Error::new_spanned(
            &input.ident,
            "Debug named requires at least one tuple shape using native field formatting",
        ));
    }
    let mut remaining = options;
    for fields in fields {
        let (options, rest) = remaining.split_at(fields.len());
        remaining = rest;
        let named_tuple = matches!(fields, Fields::Unnamed(_))
            && (named || options.iter().any(|options| options.flatten.is_some()));
        if named_tuple {
            for (field, options) in fields.iter().zip(options) {
                if !matches!(options.policy, FieldPolicy::Skip | FieldPolicy::Omit)
                    && options.flatten.is_none()
                {
                    let message = if named {
                        "Debug named tuple requires every output field to use summary = path with flatten(member, ...); skip and omit are also allowed"
                    } else {
                        "Debug tuple flatten requires every output field to use summary = path with flatten(member, ...); skip and omit are also allowed"
                    };
                    return Err(Error::new_spanned(field, message));
                }
            }
        }
        if matches!(fields, Fields::Named(_)) || named_tuple {
            let mut seen = HashMap::new();
            for (field, options) in fields.iter().zip(options) {
                if matches!(options.policy, FieldPolicy::Skip | FieldPolicy::Omit) {
                    continue;
                }
                let labels: Vec<LitStr> = match &options.flatten {
                    Some(members) => members.iter().map(label).collect(),
                    None => vec![options
                        .rename
                        .clone()
                        .unwrap_or_else(|| label(field.ident.as_ref().expect("named field")))],
                };
                for label in labels {
                    if let Some(previous) = seen.insert(label.value(), label.span()) {
                        let mut error = Error::new_spanned(
                            label,
                            "duplicate Debug output label in the same struct or variant",
                        );
                        error.combine(Error::new(previous, "the first output label is here"));
                        return Err(error);
                    }
                }
            }
        }
    }
    Ok(())
}

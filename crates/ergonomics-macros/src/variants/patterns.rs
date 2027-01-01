use super::*;

pub(super) fn ignore_pattern(variant: &Variant) -> TokenStream {
    let name = &variant.ident;
    match &variant.fields {
        Fields::Unit => quote!(Self::#name),
        Fields::Unnamed(_) => quote!(Self::#name(..)),
        Fields::Named(_) => quote!(Self::#name { .. }),
    }
}

pub(super) fn payload_pattern(variant: &Variant, bindings: &[Ident]) -> TokenStream {
    let name = &variant.ident;
    match &variant.fields {
        Fields::Unit => quote!(Self::#name),
        Fields::Unnamed(_) => quote!(Self::#name(#(#bindings),*)),
        Fields::Named(fields) => {
            let names = fields.named.iter().map(|field| &field.ident);
            quote!(Self::#name { #(#names: #bindings),* })
        }
    }
}

pub(super) fn payload_shape(items: impl Iterator<Item = TokenStream>) -> TokenStream {
    let items = items.collect::<Vec<_>>();
    match items.as_slice() {
        [] => quote!(()),
        [item] => item.clone(),
        _ => quote!((#(#items),*)),
    }
}

pub(super) fn declared_names(input: &DeriveInput) -> HashSet<String> {
    let mut names = HashSet::new();
    names.insert(input.ident.unraw().to_string());
    for parameter in &input.generics.params {
        let ident = match parameter {
            GenericParam::Type(parameter) => &parameter.ident,
            GenericParam::Const(parameter) => &parameter.ident,
            GenericParam::Lifetime(parameter) => &parameter.lifetime.ident,
        };
        names.insert(ident.unraw().to_string());
    }
    if let Data::Enum(data) = &input.data {
        for variant in &data.variants {
            names.insert(variant.ident.unraw().to_string());
            for field in &variant.fields {
                if let Some(ident) = &field.ident {
                    names.insert(ident.unraw().to_string());
                }
            }
        }
    }
    names
}

pub(super) fn fresh_binding(prefix: &str, used: &mut HashSet<String>) -> Ident {
    let mut candidate = prefix.to_owned();
    let mut suffix = 0;
    while !used.insert(candidate.clone()) {
        suffix += 1;
        candidate = format!("{prefix}_{suffix}");
    }
    Ident::new(&candidate, Span::mixed_site())
}

pub(super) fn register_method(
    names: &mut HashMap<String, Span>,
    method: &Ident,
) -> syn::Result<()> {
    let key = method.unraw().to_string();
    if let Some(previous) = names.get(&key) {
        let mut error = Error::new(
            method.span(),
            format!("Variants would generate `{key}` more than once"),
        );
        error.combine(Error::new(*previous, "the first generated method is here"));
        return Err(error);
    }
    names.insert(key, method.span());
    Ok(())
}

pub(super) fn register_stem(
    stems: &mut HashMap<String, Span>,
    stem: &str,
    span: Span,
) -> syn::Result<()> {
    if let Some(previous) = stems.get(stem) {
        let mut error = Error::new(
            span,
            format!(
                "Variants method stem `{stem}` is already used by another selected variant; choose a distinct name"
            ),
        );
        error.combine(Error::new(
            *previous,
            "the first selected variant with this stem is here",
        ));
        return Err(error);
    }
    stems.insert(stem.to_owned(), span);
    Ok(())
}

/// Split lower/digit-to-upper transitions and the end of an acronym. Explicit
/// underscores remain unchanged, including leading ones. A name override lets
/// authors choose domain-specific acronym spelling without another dependency.
pub(super) fn snake_case(name: &str) -> String {
    let characters = name.chars().collect::<Vec<_>>();
    let mut output = String::new();
    for (index, character) in characters.iter().copied().enumerate() {
        if index > 0 && character.is_uppercase() {
            let previous = characters[index - 1];
            let next_is_lowercase = characters
                .get(index + 1)
                .is_some_and(|next| next.is_lowercase());
            if (previous.is_lowercase()
                || previous.is_numeric()
                || (previous.is_uppercase() && next_is_lowercase))
                && !output.ends_with('_')
            {
                output.push('_');
            }
        }
        output.extend(character.to_lowercase());
    }
    output
}

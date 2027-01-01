use super::*;

pub(super) fn validate_method_names(fields: &[InputField], finish_name: &str) -> syn::Result<()> {
    let mut seen: HashMap<String, Span> = HashMap::new();
    for field in fields {
        let name = field.ident.unraw().to_string();
        if name == finish_name {
            let message = if finish_name == "call" {
                "input call conflicts with the generated call() method; rename the parameter"
            } else {
                "field build conflicts with the generated build() method; rename the field"
            };
            return Err(syn::Error::new(field.ident.span(), message));
        }
        let mut names = vec![name.clone()];
        if field.optional_inner.is_some() {
            names.push(format!("maybe_{name}"));
        }
        for name in names {
            if let Some(previous) = seen.insert(name.clone(), field.ident.span()) {
                let mut error = syn::Error::new(
                    field.ident.span(),
                    format!("generated builder method {name} conflicts with another input"),
                );
                error.combine(syn::Error::new(previous, "the conflicting input is here"));
                return Err(error);
            }
        }
    }
    Ok(())
}

pub(super) fn generic_names(generics: &Generics) -> HashSet<String> {
    generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Type(parameter) => parameter.ident.unraw().to_string(),
            GenericParam::Const(parameter) => parameter.ident.unraw().to_string(),
            GenericParam::Lifetime(parameter) => parameter.lifetime.ident.to_string(),
        })
        .collect()
}

pub(super) fn field_marker(field: &InputField) -> Ident {
    format_ident!("Field_{}", field.ident.unraw(), span = Span::mixed_site())
}

pub(super) fn fresh_ident(base: &str, used: &mut HashSet<String>) -> Ident {
    let mut candidate = base.to_owned();
    while !used.insert(candidate.clone()) {
        candidate.push('_');
    }
    Ident::new(&candidate, Span::mixed_site())
}

pub(super) fn generic_arguments(generics: &Generics) -> Vec<TokenStream> {
    generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Type(parameter) => {
                let ident = &parameter.ident;
                quote!(#ident)
            }
            GenericParam::Const(parameter) => {
                let ident = &parameter.ident;
                quote!(#ident)
            }
            GenericParam::Lifetime(parameter) => {
                let lifetime = &parameter.lifetime;
                quote!(#lifetime)
            }
        })
        .collect()
}

/// Track every named generic without pretending that an unfinished call owns
/// its eventual output or any omitted input. In particular, raw pointers under
/// a function-pointer marker do not add Send, Sync, or drop-check requirements
/// to a type parameter. Supplied values still live in their actual state slots.
pub(super) fn function_marker(generics: &Generics, fields: &[InputField]) -> TokenStream {
    let markers = generics
        .params
        .iter()
        .filter_map(|parameter| match parameter {
            GenericParam::Lifetime(parameter) => {
                let lifetime = &parameter.lifetime;
                Some(quote!(&#lifetime ()))
            }
            GenericParam::Type(parameter) => {
                let name = &parameter.ident;
                Some(quote!(*const #name))
            }
            GenericParam::Const(_) => None,
        });
    // Mentioning input types preserves the well-formedness bounds implied by
    // their original function parameters, such as T: 'a from &'a T. Keeping
    // these inside fn() -> (...) does not pretend the builder owns an omitted
    // input and does not impose that input's auto traits.
    let inputs = fields
        .iter()
        .filter(|field| field.opaque.is_none())
        .map(|field| &field.ty);
    quote!((#(#inputs,)* #(#markers,)*))
}

pub(super) fn builder_type(
    builder: &Ident,
    arguments: &[TokenStream],
    state: &TokenStream,
) -> TokenStream {
    quote!(#builder<#(#arguments,)* #state>)
}

pub(super) fn tuple(items: &[TokenStream]) -> TokenStream {
    quote!((#(#items,)*))
}

pub(super) fn combine_error(slot: &mut Option<syn::Error>, error: syn::Error) {
    if let Some(existing) = slot {
        existing.combine(error);
    } else {
        *slot = Some(error);
    }
}

use super::*;

pub(super) fn discriminant_type(attributes: &[Attribute]) -> syn::Result<TokenStream> {
    const INTEGERS: [&str; 12] = [
        "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
    ];
    for attribute in attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("repr"))
    {
        let representations =
            attribute.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
        for representation in representations {
            if let Meta::Path(path) = representation {
                if let Some(integer) = path
                    .get_ident()
                    .filter(|ident| INTEGERS.iter().any(|integer| *ident == integer))
                {
                    return Ok(quote!(::core::primitive::#integer));
                }
            }
        }
    }
    Ok(quote!(::core::primitive::isize))
}

pub(super) fn discriminant_values(
    data: &DataEnum,
    repr: &TokenStream,
    names: &mut Names,
) -> Vec<TokenStream> {
    let mut base = quote!(0);
    let mut offset = 0usize;
    data.variants
        .iter()
        .map(|variant| {
            if let Some((_, expression)) = &variant.discriminant {
                base = quote!(#expression);
                offset = 0;
            }
            let initial = names.fresh("__ergonomics_discriminant_base");
            // The original enum validates duplicate values and overflow. A signed
            // representation can have a valid implicit run longer than its largest
            // positive value (for example i8: -128 through 127). Narrowing only our
            // offset and adding modulo that representation reproduces every valid
            // value without introducing an invalid signed integer literal.
            let value = if offset == 0 {
                quote!(#initial)
            } else {
                let offset = syn::LitInt::new(&format!("{offset}u128"), Span::mixed_site());
                quote!(<#repr>::wrapping_add(#initial, #offset as #repr))
            };
            offset += 1;
            // Inline const retains the actual impl's Self and the original
            // expression's constant context. An array element also retains a
            // context where parenthesized discriminants do not become an
            // unused_parens warning when replayed. The array exists only during
            // constant evaluation; no helper enum, cast of a user value, layout
            // access, or runtime evaluation of the expression is needed.
            quote! {
                const {
                    let [#initial]: [#repr; 1] = [#base];
                    #value
                }
            }
        })
        .collect()
}

pub(super) fn member(field: &Field, index: usize) -> Member {
    match &field.ident {
        Some(ident) => Member::Named(ident.clone()),
        None => Member::Unnamed(index.into()),
    }
}

pub(super) fn field_bindings(fields: &Fields, names: &mut Names, prefix: &str) -> Vec<Ident> {
    fields.iter().map(|_| names.fresh(prefix)).collect()
}

pub(super) fn borrowed_pattern(
    path: TokenStream,
    fields: &Fields,
    bindings: &[Ident],
) -> TokenStream {
    match fields {
        Fields::Named(fields) => {
            let names = fields.named.iter().map(|field| &field.ident);
            quote!(&#path { #(#names: ref #bindings,)* })
        }
        Fields::Unnamed(_) => quote!(&#path(#(ref #bindings,)*)),
        Fields::Unit => quote!(&#path),
    }
}

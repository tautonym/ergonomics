use super::*;

pub(super) fn ordering_body(
    input: &DeriveInput,
    other: &Ident,
    selected: OrderingTrait,
    names: &mut Names,
) -> syn::Result<TokenStream> {
    match &input.data {
        Data::Struct(data) => Ok(compare_sequence(
            data.fields.iter().enumerate().map(|(index, field)| {
                let member = member(field, index);
                compare_field(
                    field,
                    quote!(&self.#member),
                    quote!(&#other.#member),
                    selected,
                )
            }),
            selected,
            names,
        )),
        Data::Enum(data) if data.variants.is_empty() => Ok(quote!(match *self {})),
        Data::Enum(data) => {
            let mut arms = Vec::new();
            for variant in &data.variants {
                let variant_name = &variant.ident;
                let path = quote!(Self::#variant_name);
                let left = field_bindings(&variant.fields, names, "__ergonomics_left_field");
                let right = field_bindings(&variant.fields, names, "__ergonomics_right_field");
                let left_pattern = borrowed_pattern(path.clone(), &variant.fields, &left);
                let right_pattern = borrowed_pattern(path, &variant.fields, &right);
                let comparisons =
                    variant
                        .fields
                        .iter()
                        .zip(&left)
                        .zip(&right)
                        .map(|((field, left), right)| {
                            compare_field(field, quote!(#left), quote!(#right), selected)
                        });
                let body = compare_sequence(comparisons, selected, names);
                arms.push(quote!((#left_pattern, #right_pattern) => { #body },));
            }
            // A single variant already exhausts the pair. The fallback only
            // orders distinct variants and never inspects their payloads.
            let mismatch = if data.variants.len() > 1 {
                let body = compare_discriminants(input, data, other, selected, names)?;
                quote!(_ => { #body },)
            } else {
                TokenStream::new()
            };
            Ok(quote! {
                match (self, #other) {
                    #(#arms)*
                    #mismatch
                }
            })
        }
        Data::Union(_) => unreachable!("validated struct or enum"),
    }
}

pub(super) fn compare_field(
    field: &Field,
    left: TokenStream,
    right: TokenStream,
    selected: OrderingTrait,
) -> TokenStream {
    let ty = &field.ty;
    let path = selected.path();
    let method = selected.method();
    quote_spanned!(ty.span()=> <#ty as #path>::#method(#left, #right))
}

pub(super) fn compare_sequence(
    comparisons: impl IntoIterator<Item = TokenStream>,
    selected: OrderingTrait,
    names: &mut Names,
) -> TokenStream {
    let mut comparisons = comparisons.into_iter().collect::<Vec<_>>();
    let equal = selected.wrap(quote!(::core::cmp::Ordering::Equal));
    let Some(last) = comparisons.pop() else {
        return equal;
    };
    let steps = comparisons.into_iter().map(|comparison| {
        let result = names.fresh("__ergonomics_ordering");
        quote! {
            match #comparison {
                #equal => {},
                #result => return #result,
            }
        }
    });
    quote! {
        #(#steps)*
        #last
    }
}

pub(super) fn compare_discriminants(
    input: &DeriveInput,
    data: &DataEnum,
    other: &Ident,
    selected: OrderingTrait,
    names: &mut Names,
) -> syn::Result<TokenStream> {
    let repr = discriminant_type(&input.attrs)?;
    let values = discriminant_values(data, &repr, names);
    let arms = data
        .variants
        .iter()
        .zip(values)
        .map(|(variant, value)| {
            let name = &variant.ident;
            let pattern = match &variant.fields {
                Fields::Named(_) => quote!(&Self::#name { .. }),
                Fields::Unnamed(_) => quote!(&Self::#name(..)),
                Fields::Unit => quote!(&Self::#name),
            };
            quote!(#pattern => #value,)
        })
        .collect::<Vec<_>>();
    let left = names.fresh("__ergonomics_left_discriminant");
    let right = names.fresh("__ergonomics_right_discriminant");
    let comparison = selected.wrap(quote!(
        <#repr as ::core::cmp::Ord>::cmp(&#left, &#right)
    ));
    Ok(quote! {
        let #left: #repr = match self { #(#arms)* };
        let #right: #repr = match #other { #(#arms)* };
        #comparison
    })
}

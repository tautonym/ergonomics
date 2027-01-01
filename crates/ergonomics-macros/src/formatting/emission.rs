use super::*;

pub(super) fn render_format(
    format: Format,
    fields: &Fields,
    values: Vec<TokenStream>,
    formatter: &Ident,
    names: &mut Names,
    bounds: &mut Bounds<'_>,
    attribute_name: &str,
) -> syn::Result<(TokenStream, HashSet<usize>)> {
    match format {
        Format::Template(literal) => {
            let template = parse_template(&literal, fields, names)?;
            let mut used_fields = HashSet::new();
            let arguments = template.arguments.iter().map(|argument| {
                used_fields.insert(argument.field);
                let name = &argument.name;
                let value = &values[argument.field];
                if argument.pointer {
                    // Pointer for &T describes the reference, so an additional
                    // borrowed wrapper would change which address is printed.
                    quote!(#name = #value)
                } else {
                    // Formatting arguments must themselves be Sized. Borrowing
                    // permits an unsized field such as str or [T]; every other
                    // formatting trait forwards through this shared reference.
                    quote!(#name = &(#value))
                }
            });
            let arguments = arguments.collect::<Vec<_>>();
            for (index, format_trait) in template.requirements {
                bounds.require(
                    &fields.iter().nth(index).expect("resolved field").ty,
                    format_trait,
                );
            }
            let literal = template.literal;
            Ok((
                quote!(::core::write!(#formatter, #literal #(, #arguments)*)),
                used_fields,
            ))
        }
        Format::Transparent(span) => {
            if fields.len() != 1 {
                return Err(Error::new(
                    span,
                    format!("#[{attribute_name}(transparent)] requires exactly one field"),
                ));
            }
            let ty = &fields.iter().next().expect("one field").ty;
            bounds.require(ty, FormatTrait::Display);
            let value = &values[0];
            Ok((
                // Delegate directly so width, alignment, precision, alternate,
                // and sign flags reach the inner Display implementation.
                quote!(<#ty as ::core::fmt::Display>::fmt(&(#value), #formatter)),
                HashSet::from([0]),
            ))
        }
    }
}

pub(super) fn variant_pattern(
    variant: &Variant,
    bindings: &[Ident],
    used: &HashSet<usize>,
) -> TokenStream {
    let variant_name = &variant.ident;
    match &variant.fields {
        Fields::Named(fields) => {
            let selected = fields
                .named
                .iter()
                .enumerate()
                .filter(|(index, _)| used.contains(index))
                .map(|(index, field)| {
                    let member = field.ident.as_ref().expect("named field");
                    let binding = &bindings[index];
                    quote!(#member: #binding)
                });
            quote!(Self::#variant_name { #(#selected,)* .. })
        }
        Fields::Unnamed(_) => {
            let selected = bindings.iter().enumerate().map(|(index, binding)| {
                if used.contains(&index) {
                    quote!(#binding)
                } else {
                    quote!(_)
                }
            });
            quote!(Self::#variant_name(#(#selected),*))
        }
        Fields::Unit => quote!(Self::#variant_name),
    }
}

use super::*;

pub(super) fn partial_eq_body(
    input: &DeriveInput,
    other: &Ident,
    names: &mut Names,
) -> TokenStream {
    match &input.data {
        Data::Struct(data) => all_equal(data.fields.iter().enumerate().map(|(index, field)| {
            let member = member(field, index);
            compare_field(field, quote!(&self.#member), quote!(&#other.#member))
        })),
        Data::Enum(data) if data.variants.is_empty() => quote!(match *self {}),
        Data::Enum(data) => {
            let arms =
                data.variants.iter().map(|variant| {
                    let variant_name = &variant.ident;
                    let path = quote!(Self::#variant_name);
                    let left = field_bindings(&variant.fields, names, "__ergonomics_left_field");
                    let right = field_bindings(&variant.fields, names, "__ergonomics_right_field");
                    let left_pattern = borrowed_pattern(path.clone(), &variant.fields, &left);
                    let right_pattern = borrowed_pattern(path, &variant.fields, &right);
                    let comparisons = variant.fields.iter().zip(&left).zip(&right).map(
                        |((field, left), right)| {
                            compare_field(field, quote!(#left), quote!(#right))
                        },
                    );
                    let equal = all_equal(comparisons);
                    quote!((#left_pattern, #right_pattern) => #equal,)
                });
            // A single variant already exhausts the pair. Omitting an
            // unreachable fallback keeps warnings-denied consumers clean.
            let mismatch = (data.variants.len() > 1).then(|| quote!(_ => false,));
            quote! {
                match (self, #other) {
                    #(#arms)*
                    #mismatch
                }
            }
        }
        Data::Union(_) => unreachable!("validated struct or enum"),
    }
}

pub(super) fn compare_field(field: &Field, left: TokenStream, right: TokenStream) -> TokenStream {
    let ty = &field.ty;
    quote_spanned!(ty.span()=> <#ty as ::core::cmp::PartialEq>::eq(#left, #right))
}

pub(super) fn all_equal(comparisons: impl IntoIterator<Item = TokenStream>) -> TokenStream {
    let mut comparisons = comparisons.into_iter();
    match comparisons.next() {
        Some(first) => quote!(#first #(&& #comparisons)*),
        None => quote!(true),
    }
}

pub(super) fn hash_body(input: &DeriveInput, state: &Ident, names: &mut Names) -> TokenStream {
    match &input.data {
        Data::Struct(data) => {
            let hashes = data.fields.iter().enumerate().map(|(index, field)| {
                let member = member(field, index);
                hash_field(field, quote!(&self.#member), state)
            });
            quote!(#(#hashes)*)
        }
        Data::Enum(data) if data.variants.is_empty() => quote!(match *self {}),
        Data::Enum(data) => {
            let arms = data.variants.iter().map(|variant| {
                let variant_name = &variant.ident;
                let path = quote!(Self::#variant_name);
                let bindings = field_bindings(&variant.fields, names, "__ergonomics_hash_field");
                let pattern = borrowed_pattern(path, &variant.fields, &bindings);
                let hashes = variant
                    .fields
                    .iter()
                    .zip(&bindings)
                    .map(|(field, binding)| hash_field(field, quote!(#binding), state));
                quote!(#pattern => { #(#hashes)* },)
            });
            quote! {
                // The standard discriminant hash distinguishes variant tags.
                // Its representation is deliberately not a wire-format API.
                <::core::mem::Discriminant<Self> as ::core::hash::Hash>::hash(
                    &::core::mem::discriminant(self),
                    #state,
                );
                match self {
                    #(#arms)*
                }
            }
        }
        Data::Union(_) => unreachable!("validated struct or enum"),
    }
}

pub(super) fn hash_field(field: &Field, borrowed: TokenStream, state: &Ident) -> TokenStream {
    let ty = &field.ty;
    quote_spanned!(ty.span()=> <#ty as ::core::hash::Hash>::hash(#borrowed, #state);)
}

pub(super) fn eq_field_proof(
    input: &DeriveInput,
    generics: &Generics,
    names: &mut Names,
) -> TokenStream {
    let fields = all_fields(input);
    if fields.is_empty() {
        return TokenStream::new();
    }
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let validation_trait = names.fresh("__ErgonomicsFieldsEq");
    let validation_method = names.fresh("__ergonomics_assert_fields_eq");
    let require_eq = names.fresh("__ergonomics_require_eq");
    let field_parameter = names.fresh("__ErgonomicsEqField");
    let checks = fields.iter().map(|field| {
        let ty = &field.ty;
        quote_spanned!(ty.span()=> #require_eq::<#ty>();)
    });
    // Eq itself is an empty marker, so an override cannot be validated by a
    // generated Eq method body. This private, never-invoked trait method is
    // type-checked under exactly the public impl's bounds. It requires every
    // actual field to implement Eq even with bound(), while recursive fields
    // can use the public Eq impl rather than a circular inferred predicate.
    // Keeping the check in an owner impl also preserves Self in field types.
    // No hidden or deprecated standard-library derive hooks are used.
    quote! {
        const _: () = {
            trait #validation_trait {
                fn #validation_method(&self);
            }

            #[automatically_derived]
            impl #impl_generics #validation_trait for #name #type_generics #where_clause {
                fn #validation_method(&self) {
                    fn #require_eq<#field_parameter: ?::core::marker::Sized + ::core::cmp::Eq>() {}
                    #(#checks)*
                }
            }
        };
    }
}

pub(super) fn member(field: &Field, index: usize) -> Member {
    field
        .ident
        .clone()
        .map(Member::Named)
        .unwrap_or_else(|| Member::Unnamed(syn::Index::from(index)))
}

pub(super) fn field_bindings(fields: &Fields, names: &mut Names, prefix: &str) -> Vec<Ident> {
    fields.iter().map(|_| names.fresh(prefix)).collect()
}

pub(super) fn borrowed_pattern(
    path: TokenStream,
    fields: &Fields,
    bindings: &[Ident],
) -> TokenStream {
    // Explicit outer reference patterns reset match ergonomics. Their ref
    // bindings work in both Rust 2021 and 2024 without moving any field.
    match fields {
        Fields::Named(fields) => {
            let names = fields.named.iter().map(|field| &field.ident);
            quote!(&#path { #(#names: ref #bindings,)* })
        }
        Fields::Unnamed(_) => quote!(&#path(#(ref #bindings,)*)),
        Fields::Unit => quote!(&#path),
    }
}

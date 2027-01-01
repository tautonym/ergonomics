use super::{all_fields, with_predicates, Names, TypeOptions};
use proc_macro2::TokenStream;
use quote::quote;
use syn::{parse_quote, Data, DeriveInput, Error};

pub(super) fn expand(input: &DeriveInput, options: TypeOptions) -> syn::Result<TokenStream> {
    if let Data::Enum(data) = &input.data {
        for variant in &data.variants {
            if let Some(attribute) = variant
                .attrs
                .iter()
                .find(|attribute| attribute.path().is_ident("debug"))
            {
                return Err(Error::new_spanned(
                    attribute,
                    "Debug display forwards the whole value; variant #[debug(...)] policies are not allowed",
                ));
            }
        }
    }
    for field in all_fields(input) {
        if let Some(attribute) = field
            .attrs
            .iter()
            .find(|attribute| attribute.path().is_ident("debug"))
        {
            return Err(Error::new_spanned(
                attribute,
                "Debug display forwards the whole value; field #[debug(...)] policies are not allowed",
            ));
        }
    }
    let authored_bounds = options
        .bounds
        .as_ref()
        .is_some_and(|bounds| !bounds.is_empty());
    let predicates = options
        .bounds
        .unwrap_or_else(|| vec![parse_quote!(Self: ::core::fmt::Display)]);
    let generics = with_predicates(&input.generics, predicates);
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let mut names = Names::new(input);
    let formatter = names.fresh("__ergonomics_debug_formatter");
    let bound_use = if authored_bounds {
        crate::bound_liveness::expand(name, &generics, names.fresh("__ErgonomicsExplicitBounds"))
    } else {
        TokenStream::new()
    };
    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics ::core::fmt::Debug for #name #type_generics #where_clause {
            fn fmt(&self, #formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::fmt::Display::fmt(self, #formatter)
            }
        }
        #bound_use
    })
}

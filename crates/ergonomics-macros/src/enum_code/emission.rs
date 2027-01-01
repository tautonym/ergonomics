//! Inherent exact lookup and separately selected standard traits.

use super::{catalog, fresh_binding, parse_error, Code, DeriveInput, Options, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::GenericParam;

pub(super) fn expand(input: &DeriveInput, options: &Options, codes: &[Code<'_>]) -> TokenStream {
    let name = &input.ident;
    let visibility = &input.vis;
    let (impl_generics, _, where_clause) = input.generics.split_for_impl();
    // A named parse error can share a const parameter's spelling. Explicit
    // expression arguments prevent that generated type from winning lookup.
    let type_generics = owner_arguments(input);
    let canonical = codes.iter().map(|code| &code.canonical).collect::<Vec<_>>();
    let variants = codes
        .iter()
        .map(|code| &code.variant.ident)
        .collect::<Vec<_>>();
    let input_name = fresh_binding(input, "__ergonomics_code_input");
    let formatter = fresh_binding(input, "__ergonomics_code_formatter");
    let parsed_value = fresh_binding(input, "__ergonomics_code_value");
    let parse_arms = codes.iter().map(|code| {
        let name = &code.variant.ident;
        let canonical = &code.canonical;
        let aliases = &code.aliases;
        quote! {
            #canonical #(| #aliases)* => ::core::option::Option::Some(Self::#name),
        }
    });
    let display = options.display.then(|| {
        quote! {
            impl #impl_generics ::core::fmt::Display for #name #type_generics #where_clause {
                fn fmt(&self, #formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    ::core::fmt::Formatter::pad(#formatter, Self::as_str(self))
                }
            }
        }
    });
    let parsing = options.from_str.then(|| {
        let error = format_ident!("{}ParseError", name.unraw(), span = name.span());
        let companion = parse_error::expand(input, &error);
        quote! {
            #companion

            impl #impl_generics ::core::str::FromStr for #name #type_generics #where_clause {
                type Err = #error;

                fn from_str(
                    #input_name: &::core::primitive::str,
                ) -> ::core::result::Result<Self, <Self as ::core::str::FromStr>::Err> {
                    match Self::parse_code(#input_name) {
                        ::core::option::Option::Some(#parsed_value) => {
                            ::core::result::Result::Ok(#parsed_value)
                        }
                        ::core::option::Option::None => ::core::result::Result::Err(#error {}),
                    }
                }
            }
        }
    });
    let catalog = options.catalog.then(|| catalog::expand(input, codes));
    quote! {
        impl #impl_generics #name #type_generics #where_clause {
            /// Canonical string codes in declaration order, excluding input aliases.
            #visibility const CODES: &'static [&'static ::core::primitive::str] = &[#(#canonical),*];

            /// Returns this variant's explicit canonical code without allocating.
            #[must_use = "this method returns the canonical string code"]
            #visibility const fn as_str(&self) -> &'static ::core::primitive::str {
                match self {
                    #(Self::#variants => #canonical,)*
                }
            }

            /// Looks up an exact canonical code or alias; unknown input returns None.
            ///
            /// Input is not trimmed, normalized, case-folded, copied, or retained.
            #[must_use = "handle the matching variant or the unknown input"]
            #visibility fn parse_code(#input_name: &::core::primitive::str) -> ::core::option::Option<Self> {
                match #input_name {
                    #(#parse_arms)*
                    _ => ::core::option::Option::None,
                }
            }

            #catalog
        }
        #display
        #parsing
    }
}

fn owner_arguments(input: &DeriveInput) -> TokenStream {
    if input.generics.params.is_empty() {
        return TokenStream::new();
    }
    let arguments = input
        .generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Lifetime(parameter) => {
                let lifetime = &parameter.lifetime;
                quote!(#lifetime)
            }
            GenericParam::Type(parameter) => {
                let name = &parameter.ident;
                quote!(#name)
            }
            GenericParam::Const(parameter) => {
                let name = &parameter.ident;
                quote!({ #name })
            }
        });
    quote!(<#(#arguments),*>)
}

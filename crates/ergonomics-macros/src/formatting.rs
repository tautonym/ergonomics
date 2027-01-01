//! Shared explicit formatting for the Display and Error derives.

use std::collections::{HashMap, HashSet};

use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use quote::{quote, ToTokens};
use syn::ext::IdentExt;
use syn::parse::{ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit_mut::VisitMut;
use syn::{
    Attribute, Data, DeriveInput, Error, Fields, GenericParam, LitStr, Member, Meta, Token, Type,
    Variant, WherePredicate,
};

enum Format {
    Template(LitStr),
    Transparent(Span),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum FormatTrait {
    Display,
    Debug,
    Binary,
    Octal,
    LowerHex,
    UpperHex,
    Pointer,
    LowerExp,
    UpperExp,
}

impl FormatTrait {
    fn path(self) -> TokenStream {
        match self {
            Self::Display => quote!(::core::fmt::Display),
            Self::Debug => quote!(::core::fmt::Debug),
            Self::Binary => quote!(::core::fmt::Binary),
            Self::Octal => quote!(::core::fmt::Octal),
            Self::LowerHex => quote!(::core::fmt::LowerHex),
            Self::UpperHex => quote!(::core::fmt::UpperHex),
            Self::Pointer => quote!(::core::fmt::Pointer),
            Self::LowerExp => quote!(::core::fmt::LowerExp),
            Self::UpperExp => quote!(::core::fmt::UpperExp),
        }
    }
}

struct Argument {
    field: usize,
    name: Ident,
    pointer: bool,
}

struct Template {
    literal: LitStr,
    arguments: Vec<Argument>,
    requirements: Vec<(usize, FormatTrait)>,
}

/// Error reuses exactly the same formatting rules, with its own helper name.
pub(crate) fn expand_display(
    input: &DeriveInput,
    attribute_name: &str,
) -> syn::Result<TokenStream> {
    reject_generic_attributes(input, attribute_name)?;
    reject_packed(input, attribute_name)?;

    let mut names = Names::new(input);
    let formatter = names.fresh("__ergonomics_formatter");
    let mut bounds = Bounds::new(input);
    let body = match &input.data {
        Data::Struct(data) => {
            validate_fields(&data.fields, attribute_name)?;
            let format =
                required_format(&input.attrs, attribute_name, "struct", input.ident.span())?;
            let members = data
                .fields
                .iter()
                .enumerate()
                .map(|(index, field)| {
                    field
                        .ident
                        .clone()
                        .map(Member::Named)
                        .unwrap_or_else(|| Member::Unnamed(syn::Index::from(index)))
                })
                .collect::<Vec<_>>();
            let values = members.iter().map(|member| quote!(self.#member)).collect();
            render_format(
                format,
                &data.fields,
                values,
                &formatter,
                &mut names,
                &mut bounds,
                attribute_name,
            )?
            .0
        }
        Data::Enum(data) => {
            if let Some(attribute) = matching_attribute(&input.attrs, attribute_name) {
                return Err(Error::new_spanned(
                    attribute,
                    format!(
                        "put #[{attribute_name}(...)] on every enum variant, not on the enum itself"
                    ),
                ));
            }
            let mut arms = Vec::new();
            for variant in &data.variants {
                reject_conditional(&variant.attrs, attribute_name, "variants")?;
                validate_fields(&variant.fields, attribute_name)?;
                let format = required_format(
                    &variant.attrs,
                    attribute_name,
                    "variant",
                    variant.ident.span(),
                )?;
                let bindings = variant
                    .fields
                    .iter()
                    .map(|_| names.fresh("__ergonomics_field"))
                    .collect::<Vec<_>>();
                // write! borrows each argument expression. Dereferencing the
                // borrowed pattern binding restores the *field's* type. This
                // matters for Pointer: formatting the reference binding itself
                // would print the address of a pointer field instead of its value.
                let values = bindings.iter().map(|binding| quote!(*#binding)).collect();
                let (body, used_fields) = render_format(
                    format,
                    &variant.fields,
                    values,
                    &formatter,
                    &mut names,
                    &mut bounds,
                    attribute_name,
                )?;
                let pattern = variant_pattern(variant, &bindings, &used_fields);
                arms.push(quote!(#pattern => #body,));
            }
            if arms.is_empty() {
                // The pointee of a reference to an empty enum is uninhabited;
                // matching the reference itself would not be exhaustive.
                quote!(match *self {})
            } else {
                quote!(match self { #(#arms)* })
            }
        }
        Data::Union(_) => {
            return Err(Error::new_spanned(
                &input.ident,
                format!(
                    "{} supports structs and enums, not unions",
                    derive_name(attribute_name)
                ),
            ));
        }
    };

    let mut generics = input.generics.clone();
    if !bounds.predicates.is_empty() {
        generics
            .make_where_clause()
            .predicates
            .extend(bounds.predicates);
    }
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics ::core::fmt::Display for #name #type_generics #where_clause {
            fn fmt(
                &self,
                #formatter: &mut ::core::fmt::Formatter<'_>,
            ) -> ::core::fmt::Result {
                #body
            }
        }
    })
}

/// The Error engine needs the same parsed transparent selection when choosing
/// source-chain behavior. Required placement is checked by expand_display.
pub(crate) fn is_transparent(attributes: &[Attribute], attribute_name: &str) -> syn::Result<bool> {
    Ok(matches!(
        optional_format(attributes, attribute_name)?,
        Some(Format::Transparent(_))
    ))
}

#[allow(clippy::too_many_arguments)]
mod parsing;
use parsing::*;

mod emission;
use emission::*;

mod scope;
use scope::*;

mod validation;
use validation::*;

#[cfg(test)]
#[path = "formatting_tests.rs"]
mod tests;

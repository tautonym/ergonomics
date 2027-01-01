//! Selected field access with explicit borrowing, copying, cloning, and moves.

use std::collections::HashMap;

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::{Attribute, Data, DeriveInput, Error, Field, Fields, Ident, Member, Meta, Token};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum GetterMode {
    #[default]
    Borrow,
    Copy,
    Clone,
    Deref,
    OptionRef,
    OptionDeref,
}

#[derive(Default)]
struct Getter {
    name: Option<Ident>,
    visibility: Option<syn::Visibility>,
    mode: GetterMode,
    const_fn: Option<Span>,
    receiver: Option<Span>,
}

#[derive(Default)]
struct Projection {
    name: Option<Ident>,
    visibility: Option<syn::Visibility>,
}

pub(crate) fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    for attribute in &input.attrs {
        if attribute.path().is_ident("get") || attribute.path().is_ident("into") {
            return Err(Error::new_spanned(
                attribute,
                "put #[get] and #[into] on individual fields",
            ));
        }
    }
    reject_packed(&input.attrs)?;

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(_) | Fields::Unnamed(_) => &data.fields,
            _ => return Err(named_fields_error(&input)),
        },
        _ => return Err(named_fields_error(&input)),
    };
    if matches!(fields, Fields::Unnamed(_)) {
        for field in fields {
            if let Some(attribute) = field
                .attrs
                .iter()
                .find(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
            {
                return Err(Error::new_spanned(
                    attribute,
                    "Access does not support remaining conditional attributes on tuple fields; gate the entire tuple struct instead",
                ));
            }
        }
    }

    let mut methods = Vec::new();
    let mut names = HashMap::<String, Span>::new();
    let mut errors = None;
    for (index, field) in fields.iter().enumerate() {
        let selected = (|| {
            let get = single_attribute(field, "get")?
                .map(parse_getter)
                .transpose()?;
            let into = single_attribute(field, "into")?
                .map(parse_projection)
                .transpose()?;
            Ok::<_, Error>((get, into))
        })();
        let (get, into) = match selected {
            Ok(selected) => selected,
            Err(error) => {
                combine_error(&mut errors, error);
                continue;
            }
        };
        if get.is_none() && into.is_none() {
            continue;
        }
        if field.ident.is_none() {
            let missing_get = get.as_ref().is_some_and(|getter| getter.name.is_none());
            let missing_into = into
                .as_ref()
                .is_some_and(|projection| projection.name.is_none());
            for (missing, helper) in [(missing_get, "get"), (missing_into, "into")] {
                if missing {
                    combine_error(&mut errors, tuple_name_error(field, helper));
                }
            }
            if missing_get || missing_into {
                continue;
            }
        }
        if let Some(attribute) = field
            .attrs
            .iter()
            .find(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
        {
            combine_error(
                &mut errors,
                Error::new_spanned(
                    attribute,
                    "Access does not yet support conditional attributes on selected fields",
                ),
            );
            continue;
        }

        // Methods remain inside an inherent impl of the original type. Field
        // types containing Self keep their ordinary meaning in that scope.
        let field_name = match &field.ident {
            Some(name) => Member::Named(name.clone()),
            None => Member::Unnamed(syn::Index::from(index)),
        };
        let field_label = match &field_name {
            Member::Named(name) => name.unraw().to_string(),
            Member::Unnamed(index) => index.index.to_string(),
        };
        let field_type = &field.ty;
        let visibility = &input.vis;
        let field_docs = field
            .attrs
            .iter()
            .filter(|attribute| attribute.path().is_ident("doc"))
            .collect::<Vec<_>>();

        if let Some(getter) = get {
            let method = getter.name.clone().unwrap_or_else(|| {
                let field_name = field.ident.as_ref().expect("named field or explicit name");
                match getter.mode {
                    GetterMode::Clone => {
                        format_ident!("clone_{}", field_name.unraw(), span = field_name.span())
                    }
                    _ => field_name.clone(),
                }
            });
            if let Err(error) = register_method(&mut names, &method) {
                combine_error(&mut errors, error);
            } else {
                match emission::getter(
                    field,
                    &field_name,
                    &field_label,
                    visibility,
                    &method,
                    &getter,
                ) {
                    Ok(method) => methods.push(method),
                    Err(error) => combine_error(&mut errors, error),
                }
            }
        }

        if let Some(projection) = into {
            let visibility = projection.visibility.as_ref().unwrap_or(visibility);
            let method = projection.name.unwrap_or_else(|| {
                let field_name = field.ident.as_ref().expect("named field or explicit name");
                format_ident!("into_{}", field_name.unraw(), span = field_name.span())
            });
            if let Err(error) = register_method(&mut names, &method) {
                combine_error(&mut errors, error);
            } else {
                let documentation = format!(
                    "Consumes this value and returns `{field_label}` using ordinary field access.\n\nOther fields are dropped normally. Rust's restrictions on moving fields out of a Drop type still apply. No clone, replacement, or destructor bypass is inserted.",
                );
                // Do not mark every projection must_use: a unit projection can
                // intentionally consume its owner. Return types such as Result
                // retain their own normal must_use behavior.
                methods.push(quote! {
                    #(#field_docs)*
                    #[doc = #documentation]
                    #[allow(non_snake_case)]
                    #visibility fn #method(self) -> #field_type
                    where
                        Self: ::core::marker::Sized,
                        #field_type: ::core::marker::Sized,
                    {
                        self.#field_name
                    }
                });
            }
        }
    }

    if let Some(error) = errors {
        return Err(error);
    }
    if methods.is_empty() {
        return Ok(TokenStream::new());
    }
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #name #type_generics #where_clause {
            #(#methods)*
        }
    })
}

fn named_fields_error(input: &DeriveInput) -> Error {
    Error::new_spanned(&input.ident, "Access supports structs with named fields")
}

fn tuple_name_error(field: &Field, helper: &str) -> Error {
    let attribute = field
        .attrs
        .iter()
        .find(|attribute| attribute.path().is_ident(helper))
        .expect("selected tuple helper");
    Error::new_spanned(
        attribute,
        format!("Access supports structs with named fields or explicitly named tuple accessors; tuple #[{helper}] requires `name = method_name`"),
    )
}

fn register_method(names: &mut HashMap<String, Span>, method: &Ident) -> syn::Result<()> {
    let key = method.unraw().to_string();
    if let Some(previous) = names.get(&key) {
        let mut error = Error::new(
            method.span(),
            format!("Access would generate `{key}` more than once"),
        );
        error.combine(Error::new(*previous, "the first generated method is here"));
        return Err(error);
    }
    names.insert(key, method.span());
    Ok(())
}

fn reject_packed(attributes: &[Attribute]) -> syn::Result<()> {
    for attribute in attributes
        .iter()
        .filter(|attr| attr.path().is_ident("repr"))
    {
        let representations =
            attribute.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
        for representation in representations {
            if representation.path().is_ident("packed") {
                return Err(Error::new_spanned(
                    representation,
                    "Access does not support #[repr(packed)] structs",
                ));
            }
        }
    }
    Ok(())
}

fn combine_error(errors: &mut Option<Error>, error: Error) {
    match errors {
        Some(errors) => errors.combine(error),
        None => *errors = Some(error),
    }
}

mod emission;
mod optional;
mod options;
mod visibility;
use options::*;

#[cfg(test)]
#[path = "access_tests.rs"]
mod tests;

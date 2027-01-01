//! Parse explicit group declarations and field-local membership lists.

use syn::punctuated::Punctuated;
use syn::{Attribute, Error, Ident, Token, Type, TypeReference, Visibility};

pub(super) struct Group {
    pub(super) name: Ident,
    pub(super) item: TypeReference,
    pub(super) count: Option<Ident>,
    pub(super) visibility: Option<Visibility>,
}

pub(super) fn declarations(attributes: &[Attribute]) -> syn::Result<Vec<Group>> {
    attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("group"))
        .map(declaration)
        .collect()
}

fn declaration(attribute: &Attribute) -> syn::Result<Group> {
    let mut name = None;
    let mut item = None;
    let mut count = None;
    let mut visibility = None;
    attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("name") {
            if name.is_some() {
                return Err(meta.error("duplicate group `name` option"));
            }
            name = Some(meta.value()?.parse::<Ident>()?);
        } else if meta.path.is_ident("item") {
            if item.is_some() {
                return Err(meta.error("duplicate group `item` option"));
            }
            item = Some(borrowed_item(meta.value()?.parse::<Type>()?)?);
        } else if meta.path.is_ident("count") {
            if count.is_some() {
                return Err(meta.error("duplicate group `count` option"));
            }
            count = Some(meta.value()?.parse::<Ident>()?);
        } else if meta.path.is_ident("vis") {
            if visibility.is_some() {
                return Err(meta.error("duplicate group `vis` option"));
            }
            let value = meta.value()?.parse::<Visibility>()?;
            if matches!(value, Visibility::Inherited) {
                return Err(meta.error("group `vis` requires a Rust visibility such as pub(crate)"));
            }
            visibility = Some(value);
        } else {
            return Err(meta.error("unknown group option; expected name, item, count, or vis"));
        }
        Ok(())
    })?;
    let name =
        name.ok_or_else(|| Error::new_spanned(attribute, "group requires `name = method`"))?;
    let item =
        item.ok_or_else(|| Error::new_spanned(attribute, "group requires `item = &Type`"))?;
    Ok(Group {
        name,
        item,
        count,
        visibility,
    })
}

fn borrowed_item(item: Type) -> syn::Result<TypeReference> {
    let Type::Reference(reference) = item else {
        return Err(Error::new_spanned(
            item,
            "group item must be a shared reference such as &Type or &dyn Trait",
        ));
    };
    if reference.mutability.is_some() {
        return Err(Error::new_spanned(
            reference,
            "group item must be a shared reference; mutable groups are not supported",
        ));
    }
    if let Some(lifetime) = &reference.lifetime {
        if lifetime.ident != "_" {
            return Err(Error::new_spanned(
                lifetime,
                "group item's outer lifetime must be elided or '_ to borrow from self",
            ));
        }
    }
    Ok(reference)
}

pub(super) fn memberships(attributes: &[Attribute]) -> syn::Result<Vec<Ident>> {
    let mut memberships = Vec::new();
    for attribute in attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("group"))
    {
        let names = attribute.parse_args_with(Punctuated::<Ident, Token![,]>::parse_terminated)?;
        if names.is_empty() {
            return Err(Error::new_spanned(
                attribute,
                "field group membership requires at least one declared group name",
            ));
        }
        memberships.extend(names);
    }
    Ok(memberships)
}

//! Parse the small public Patch surface without resolving arbitrary aliases.

use syn::ext::IdentExt;
use syn::{Attribute, Error, Field, GenericArgument, Ident, Meta, PathArguments, Token, Type};

use super::{FieldOptions, Options};

pub(super) fn container(attributes: &[Attribute]) -> syn::Result<Options> {
    let Some(attribute) = single(attributes)? else {
        return Ok(Options::default());
    };
    if !matches!(attribute.meta, Meta::List(_)) {
        return Err(Error::new_spanned(
            attribute,
            "expected #[patch(name = PatchName, validate = path, error = ErrorType)]",
        ));
    }
    let mut options = Options::default();
    attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("name") {
            if options.name.is_some() {
                return Err(meta.error("duplicate Patch `name` option"));
            }
            options.name = Some(meta.value()?.parse::<Ident>()?);
        } else if meta.path.is_ident("validate") {
            if options.validate.is_some() {
                return Err(meta.error("duplicate Patch `validate` option"));
            }
            options.validate = Some(meta.value()?.parse()?);
        } else if meta.path.is_ident("error") {
            if options.error.is_some() {
                return Err(meta.error("duplicate Patch `error` option"));
            }
            options.error = Some(meta.value()?.parse()?);
        } else if meta.path.is_ident("lookup") {
            if options.lookup.is_some() {
                return Err(meta.error("duplicate Patch `lookup` option"));
            }
            let (error, pair) = lookup(meta)?;
            options.lookup = Some(error);
            options.pair = pair;
        } else {
            return Err(meta.error("unknown Patch option; expected `name`, `validate`, or `error`; keyed parsing also accepts `lookup(error = Type)`"));
        }
        Ok(())
    })?;
    if options.validate.is_some() != options.error.is_some() {
        return Err(Error::new_spanned(
            attribute,
            "Patch requires `validate = path` and `error = ErrorType` together",
        ));
    }
    Ok(options)
}

fn lookup(meta: syn::meta::ParseNestedMeta<'_>) -> syn::Result<(Type, bool)> {
    if !meta.input.peek(syn::token::Paren) {
        return Err(meta.error("Patch lookup requires `lookup(error = ErrorType)`"));
    }
    let fork = meta.input.fork();
    let contents;
    syn::parenthesized!(contents in fork);
    if contents.is_empty() {
        return Err(meta.error("Patch lookup requires an explicit `error = ErrorType`"));
    }
    let mut error = None;
    let mut pair = false;
    meta.parse_nested_meta(|nested| {
        if nested.path.is_ident("error") {
            if error.is_some() {
                return Err(nested.error("duplicate Patch lookup `error` option"));
            }
            error = Some(nested.value()?.parse()?);
        } else if nested.path.is_ident("pair") {
            if pair {
                return Err(nested.error("duplicate Patch lookup `pair` option"));
            }
            if nested.input.peek(Token![=]) || nested.input.peek(syn::token::Paren) {
                return Err(nested.error("Patch lookup `pair` is a flag and takes no value"));
            }
            pair = true;
        } else {
            return Err(
                nested.error("unknown Patch lookup option; expected `error = ErrorType` or `pair`")
            );
        }
        Ok(())
    })?;
    error
        .map(|error| (error, pair))
        .ok_or_else(|| meta.error("Patch lookup requires an explicit `error = ErrorType`"))
}

pub(super) fn field(field: &Field) -> syn::Result<Option<FieldOptions>> {
    let Some(attribute) = single(&field.attrs)? else {
        return Ok(None);
    };
    let mut options = FieldOptions::default();
    match &attribute.meta {
        Meta::Path(_) => return Ok(Some(options)),
        Meta::List(_) => {}
        Meta::NameValue(_) => {
            return Err(Error::new_spanned(
                attribute,
                "expected #[patch] or #[patch(name = setter_name, into)] on a field",
            ));
        }
    }
    attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("name") {
            if options.name.is_some() {
                return Err(meta.error("duplicate Patch field `name` option"));
            }
            options.name = Some(meta.value()?.parse::<Ident>()?);
        } else if meta.path.is_ident("into") {
            if options.into.is_some() {
                return Err(meta.error("duplicate Patch field `into` option"));
            }
            if meta.input.peek(Token![=]) || meta.input.peek(syn::token::Paren) {
                return Err(meta.error("Patch `into` is a flag and takes no value"));
            }
            options.into = Some(meta.path.segments[0].ident.span());
        } else if meta.path.is_ident("key") {
            if options.key.is_some() {
                return Err(meta.error("duplicate Patch field `key` option"));
            }
            options.key = Some(meta.value()?.parse()?);
        } else if meta.path.is_ident("parse") {
            if options.parse.is_some() {
                return Err(meta.error("duplicate Patch field `parse` option"));
            }
            options.parse = Some(meta.value()?.parse()?);
        } else {
            return Err(meta.error("unknown Patch field option; expected `name` or `into`; keyed parsing also accepts paired `key = \"...\"` and `parse = path`"));
        }
        Ok(())
    })?;
    if options.key.is_some() != options.parse.is_some() {
        return Err(Error::new_spanned(
            attribute,
            "Patch keyed fields require `key = \"...\"` and `parse = path` together",
        ));
    }
    Ok(Some(options))
}

fn single(attributes: &[Attribute]) -> syn::Result<Option<&Attribute>> {
    let mut attributes = attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("patch"));
    let first = attributes.next();
    if let Some(duplicate) = attributes.next() {
        return Err(Error::new_spanned(
            duplicate,
            "use one #[patch(...)] attribute per declaration or selected field",
        ));
    }
    Ok(first)
}

pub(super) fn option_inner(ty: &Type) -> Option<Type> {
    let path = match ty {
        Type::Path(path) if path.qself.is_none() => &path.path,
        Type::Paren(parenthesized) => return option_inner(&parenthesized.elem),
        Type::Group(group) => return option_inner(&group.elem),
        _ => return None,
    };
    let names = path
        .segments
        .iter()
        .map(|segment| segment.ident.unraw().to_string())
        .collect::<Vec<_>>();
    if names != ["Option"]
        && names != ["core", "option", "Option"]
        && names != ["std", "option", "Option"]
    {
        return None;
    }
    if path
        .segments
        .iter()
        .take(path.segments.len().saturating_sub(1))
        .any(|segment| !matches!(segment.arguments, PathArguments::None))
    {
        return None;
    }
    let PathArguments::AngleBracketed(arguments) = &path.segments.last()?.arguments else {
        return None;
    };
    if arguments.args.len() != 1 {
        return None;
    }
    match arguments.args.first()? {
        GenericArgument::Type(inner) => Some(inner.clone()),
        _ => None,
    }
}

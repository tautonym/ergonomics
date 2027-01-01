//! Syntactic Option recognition without type or alias resolution.

use syn::ext::IdentExt;
use syn::{Error, GenericArgument, PathArguments, Type};

pub(super) fn inner<'a>(ty: &'a Type, mode: &str) -> syn::Result<&'a Type> {
    option_inner(ty)
        .ok_or_else(|| Error::new_spanned(ty, format!("get `{mode}` requires an Option<T> field")))
}

fn option_inner(ty: &Type) -> Option<&Type> {
    let path = match ty {
        Type::Path(path) if path.qself.is_none() => &path.path,
        Type::Paren(paren) => return option_inner(&paren.elem),
        Type::Group(group) => return option_inner(&group.elem),
        _ => return None,
    };
    let segments: Vec<_> = path.segments.iter().collect();
    let names: Vec<_> = segments
        .iter()
        .map(|segment| segment.ident.unraw().to_string())
        .collect();
    let supported_path = names == ["Option"]
        || names == ["core", "option", "Option"]
        || names == ["std", "option", "Option"];
    if !supported_path
        || segments[..segments.len().saturating_sub(1)]
            .iter()
            .any(|segment| !matches!(segment.arguments, PathArguments::None))
    {
        return None;
    }
    let PathArguments::AngleBracketed(arguments) = &segments.last()?.arguments else {
        return None;
    };
    if arguments.args.len() != 1 {
        return None;
    }
    match arguments.args.first()? {
        GenericArgument::Type(inner) => Some(inner),
        _ => None,
    }
}

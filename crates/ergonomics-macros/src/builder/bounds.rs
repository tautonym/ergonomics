//! Share repeated inferred obligations without comparing hygienic macro inputs.

use super::*;

pub(super) fn add_field_bounds(generics: &mut Generics, fields: &[InputField]) {
    let mut seen = HashSet::new();
    for field in fields {
        if field.opaque.is_some() {
            continue;
        }
        let ty = &field.ty;
        if can_share_bound(ty) && !seen.insert(ty) {
            continue;
        }
        // Keep authored predicates intact and retain the first inferred type's
        // tokens and spans. Hashing chooses membership, never emission order.
        generics
            .make_where_clause()
            .predicates
            .push(parse_quote!(#ty: ::core::marker::Sized));
    }
}

fn can_share_bound(ty: &Type) -> bool {
    // syn's equality ignores spans. Identical-looking $crate paths can name
    // different types, and macro fragments or expressions can carry hygiene.
    // Generic arguments are conservative too: `Wrapper<N>` may contain a const
    // argument even though syn parses N as a type. Do not normalize any syntax.
    match ty {
        Type::Path(path) => {
            path.qself
                .as_ref()
                .is_none_or(|qself| can_share_bound(&qself.ty))
                && path.path.segments.iter().all(|segment| {
                    segment.ident != "$crate" && matches!(segment.arguments, PathArguments::None)
                })
        }
        Type::Reference(reference) => can_share_bound(&reference.elem),
        Type::Ptr(pointer) => can_share_bound(&pointer.elem),
        Type::Slice(slice) => can_share_bound(&slice.elem),
        Type::Paren(paren) => can_share_bound(&paren.elem),
        Type::Tuple(tuple) => tuple.elems.iter().all(can_share_bound),
        Type::Never(_) => true,
        _ => false,
    }
}

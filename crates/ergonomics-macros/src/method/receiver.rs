//! Map a named nominal-owner parameter to the same ownership form of self.

use syn::ext::IdentExt;
use syn::{
    parse_quote, Error, FnArg, GenericParam, Generics, PatType, PathArguments, Type, TypePath,
};

pub(super) struct Receiver {
    pub owner: TypePath,
    pub argument: FnArg,
}

impl Receiver {
    pub(super) fn select(parameter: &PatType, generics: &Generics) -> syn::Result<Self> {
        let ty = unwrapped(&parameter.ty);
        let (owner, mut receiver): (&Type, syn::Receiver) = match ty {
            Type::Reference(reference) => {
                let lifetime = &reference.lifetime;
                let mutable = &reference.mutability;
                (
                    unwrapped(&reference.elem),
                    parse_quote!(& #lifetime #mutable self),
                )
            }
            ty => (ty, parse_quote!(self)),
        };
        let Type::Path(owner) = owner else {
            return Err(owner_error(owner));
        };
        if owner.qself.is_some()
            || owner
                .path
                .segments
                .iter()
                .enumerate()
                .any(|(index, segment)| match &segment.arguments {
                    PathArguments::None => false,
                    PathArguments::AngleBracketed(_) => index + 1 != owner.path.segments.len(),
                    PathArguments::Parenthesized(_) => true,
                })
        {
            return Err(owner_error(owner));
        }
        let root = &owner
            .path
            .segments
            .first()
            .expect("type path is nonempty")
            .ident;
        if root == "Self" {
            return Err(Error::new_spanned(
                owner,
                "method requires a concrete owner path; Self is not a module-level receiver type",
            ));
        }
        if owner.path.leading_colon.is_none()
            && generics.params.iter().any(|parameter| {
                matches!(parameter, GenericParam::Type(parameter)
                    if parameter.ident.unraw() == root.unraw())
            })
        {
            return Err(Error::new_spanned(
                owner,
                "method does not support generic receiver owners; use a concrete nominal owner type",
            ));
        }
        receiver.attrs = parameter.attrs.clone();
        Ok(Self {
            owner: owner.clone(),
            argument: FnArg::Receiver(receiver),
        })
    }
}

fn owner_error(tokens: impl quote::ToTokens) -> Error {
    Error::new_spanned(
        tokens,
        "method receiver requires a nominal owner path with generic arguments only on its final segment; use Owner, &Owner, or &mut Owner",
    )
}

fn unwrapped(mut ty: &Type) -> &Type {
    loop {
        ty = match ty {
            Type::Paren(paren) => &paren.elem,
            Type::Group(group) => &group.elem,
            _ => return ty,
        };
    }
}

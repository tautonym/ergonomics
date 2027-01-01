//! Recognize borrowed receiver syntax; Rust proves the native Pin types.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, ExprPath, GenericArgument, PathArguments, Receiver, Type, TypeReference};

pub(super) struct Projection {
    path: ExprPath,
    reference: TypeReference,
}

pub(super) fn check(
    receiver: &mut Receiver,
    project: Option<ExprPath>,
    preserve_binding: bool,
) -> syn::Result<Option<Projection>> {
    if receiver.colon_token.is_none() {
        return match project {
            None => Ok(None),
            Some(path) => Err(Error::new_spanned(
                path,
                "delegate project requires a borrowed Pin receiver",
            )),
        };
    }
    let reference = borrowed_self(&receiver.ty).ok_or_else(|| {
        Error::new_spanned(
            &*receiver,
            "delegate supports ordinary self, &self, &mut self, or a borrowed Pin receiver with #[delegate(project = path)]",
        )
    })?;
    let path = project.ok_or_else(|| {
        Error::new_spanned(
            &*receiver,
            "pinned delegate receivers require #[delegate(project = path)]",
        )
    })?;
    // Plain forwarding needs no mutable binding. Mapped expressions retain
    // the author's bindings, including reusable shared Pin receivers.
    if !preserve_binding {
        receiver.mutability = None;
    }
    Ok(Some(Projection { path, reference }))
}

fn borrowed_self(ty: &Type) -> Option<TypeReference> {
    let Type::Path(path) = ty else {
        return None;
    };
    let PathArguments::AngleBracketed(arguments) = &path.path.segments.last()?.arguments else {
        return None;
    };
    if arguments.args.len() != 1 {
        return None;
    }
    let GenericArgument::Type(Type::Reference(reference)) = arguments.args.first()? else {
        return None;
    };
    let Type::Path(referent) = &*reference.elem else {
        return None;
    };
    (referent.qself.is_none() && referent.path.is_ident("Self")).then(|| reference.clone())
}

impl Projection {
    pub(super) fn target(&self) -> TokenStream {
        let Self { path, reference } = self;
        let lifetime = &reference.lifetime;
        let mutability = &reference.mutability;
        // No path spelling is trusted, and no projection is inferred. Both
        // identity calls are native type checks without generated bindings.
        quote!(
            ::core::convert::identity::<::core::pin::Pin<&#mutability _>>(
                #path(
                    ::core::convert::identity::<::core::pin::Pin<&#lifetime #mutability Self>>(self)
                )
            )
        )
    }
}

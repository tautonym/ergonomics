//! Name the retained receiver borrow without rewriting the positional method.

use syn::{
    parse_quote, Error, GenericParam, Generics, Lifetime, Receiver, Signature, Type, TypePath,
};

use super::{attributes, generics};

pub(super) struct Retained {
    pub entry: Receiver,
    pub ty: Type,
    pub lifetime: Option<Lifetime>,
    pub method_generics: Generics,
}

pub(super) fn retain(
    owner: &TypePath,
    implementation: &Generics,
    signature: &Signature,
) -> syn::Result<Retained> {
    let Some(receiver) = signature.receiver() else {
        return Err(Error::new_spanned(
            signature,
            "method builders require a first-position self receiver",
        ));
    };
    if receiver.colon_token.is_some() {
        return Err(Error::new_spanned(receiver,
            "method builders support self, &self, or &mut self; typed receivers and Pin projection are unsupported"));
    }
    if receiver
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("builder"))
    {
        return Err(Error::new_spanned(
            receiver,
            "builder options belong on method inputs, not the receiver",
        ));
    }
    attributes::check(&receiver.attrs, attributes::Site::Parameter)?;
    let mut entry = receiver.clone();
    let mut method_generics = signature.generics.clone();
    let lifetime = if let Some((_, existing)) = &mut entry.reference {
        let lifetime = if let Some(lifetime) = existing.as_ref().filter(|value| value.ident != "_")
        {
            lifetime.clone()
        } else {
            let lifetime = generics::fresh_lifetime(owner, implementation, signature);
            method_generics
                .params
                .insert(0, GenericParam::Lifetime(parse_quote!(#lifetime)));
            lifetime
        };
        *existing = Some(lifetime.clone());
        Some(lifetime)
    } else {
        // Mutability belongs to the authored body; entry only moves the owner.
        entry.mutability = None;
        None
    };
    let ty = if let Some(lifetime) = &lifetime {
        let mutable = &entry.mutability;
        parse_quote!(&#lifetime #mutable #owner)
    } else {
        parse_quote!(#owner)
    };
    entry.ty = Box::new(if let Some(lifetime) = &lifetime {
        let mutable = &entry.mutability;
        parse_quote!(&#lifetime #mutable Self)
    } else {
        parse_quote!(Self)
    });
    Ok(Retained {
        entry,
        ty,
        lifetime,
        method_generics,
    })
}

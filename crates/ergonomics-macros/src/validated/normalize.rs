//! Keep the owner's Self scope when creating its rejection companion.

use std::collections::HashSet;

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{quote, ToTokens};
use syn::ext::IdentExt;
use syn::visit_mut::VisitMut;
use syn::{DeriveInput, Error, GenericParam, Generics, Ident, Path, PathArguments, Type};

pub(super) fn arguments(generics: &Generics) -> Vec<TokenStream> {
    generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Lifetime(parameter) => {
                let name = &parameter.lifetime;
                quote!(#name)
            }
            GenericParam::Type(parameter) => {
                let name = &parameter.ident;
                quote!(#name)
            }
            GenericParam::Const(parameter) => {
                let name = &parameter.ident;
                quote!({ #name })
            }
        })
        .collect()
}

pub(super) struct Names {
    used: HashSet<String>,
}

impl Names {
    pub(super) fn new(input: &DeriveInput) -> Self {
        fn collect(tokens: TokenStream, used: &mut HashSet<String>) {
            for token in tokens {
                match token {
                    TokenTree::Ident(name) => {
                        used.insert(name.unraw().to_string());
                    }
                    TokenTree::Group(group) => collect(group.stream(), used),
                    _ => {}
                }
            }
        }
        let mut used = HashSet::new();
        collect(input.to_token_stream(), &mut used);
        Self { used }
    }

    pub(super) fn fresh(&mut self, stem: &str) -> Ident {
        let mut index = 0;
        loop {
            let candidate = format!("{stem}{index}");
            if self.used.insert(candidate.clone()) {
                return Ident::new(&candidate, Span::mixed_site());
            }
            index += 1;
        }
    }
}

pub(super) struct Normalize {
    target: Path,
    error: Option<Error>,
}

impl Normalize {
    pub(super) fn new(target: &Type) -> Self {
        let Type::Path(target) = target else {
            unreachable!("Validated targets a nominal owner");
        };
        Self {
            target: target.path.clone(),
            error: None,
        }
    }

    pub(super) fn finish(self) -> syn::Result<()> {
        self.error.map_or(Ok(()), Err)
    }

    fn reject(&mut self, error: Error) {
        match &mut self.error {
            Some(errors) => errors.combine(error),
            None => self.error = Some(error),
        }
    }
}

impl VisitMut for Normalize {
    fn visit_item_mut(&mut self, _item: &mut syn::Item) {
        // Nested items inside const expressions have their own Self scope.
    }

    fn visit_attribute_mut(&mut self, _attribute: &mut syn::Attribute) {
        // Attribute tokens retain their authored scope and meaning.
    }

    fn visit_path_mut(&mut self, path: &mut Path) {
        syn::visit_mut::visit_path_mut(self, path);
        if path.leading_colon.is_some()
            || path
                .segments
                .first()
                .is_none_or(|segment| segment.ident != "Self")
        {
            return;
        }
        let trailing = path.segments.iter().skip(1).cloned().collect::<Vec<_>>();
        let mut target = self.target.clone();
        for segment in &mut target.segments {
            if let PathArguments::AngleBracketed(arguments) = &mut segment.arguments {
                arguments.colon2_token = Some(Default::default());
            }
        }
        target.segments.extend(trailing);
        *path = target;
    }

    fn visit_type_mut(&mut self, ty: &mut Type) {
        if matches!(ty, Type::Infer(_) | Type::ImplTrait(_) | Type::Verbatim(_)) {
            self.reject(Error::new_spanned(
                &*ty,
                "Validated requires explicit field, error, and generic types",
            ));
        }
        syn::visit_mut::visit_type_mut(self, ty);
    }

    fn visit_macro_mut(&mut self, mac: &mut syn::Macro) {
        self.reject(Error::new_spanned(
            mac,
            "Validated cannot relocate opaque macro input in field types, errors, or generics; use an explicit type or expression",
        ));
    }
}

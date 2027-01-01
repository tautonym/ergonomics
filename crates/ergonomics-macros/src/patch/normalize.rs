//! Preserve owner Self when declarations move into companion types.

use std::collections::HashSet;

use proc_macro2::Span;
use syn::ext::IdentExt;
use syn::visit_mut::VisitMut;
use syn::{Error, GenericParam, Generics, Ident, Path, PathArguments, Type};

pub(super) fn fresh_name(generics: &Generics, stem: &str, reserved: &[&Ident]) -> Ident {
    let mut used = generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Lifetime(parameter) => parameter.lifetime.ident.unraw().to_string(),
            GenericParam::Type(parameter) => parameter.ident.unraw().to_string(),
            GenericParam::Const(parameter) => parameter.ident.unraw().to_string(),
        })
        .collect::<HashSet<_>>();
    used.extend(reserved.iter().map(|name| name.unraw().to_string()));
    let mut name = stem.to_owned();
    let mut index = 0;
    while used.contains(&name) {
        name = format!("{stem}_{index}");
        index += 1;
    }
    Ident::new(&name, Span::mixed_site())
}

pub(super) struct Normalize {
    target: Path,
    error: Option<Error>,
}

impl Normalize {
    pub(super) fn new(target: &Type) -> Self {
        let Type::Path(target) = target else {
            unreachable!("Patch targets a named owner");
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
        // Items nested inside const expressions have their own Self scope.
    }

    fn visit_attribute_mut(&mut self, _attribute: &mut syn::Attribute) {
        // Authored documentation and lint attributes do not change type scope.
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
        match ty {
            Type::Infer(_) | Type::ImplTrait(_) | Type::Verbatim(_) => {
                self.reject(Error::new_spanned(
                    &*ty,
                    "Patch requires explicit field, error, and generic types",
                ))
            }
            _ => {}
        }
        syn::visit_mut::visit_type_mut(self, ty);
    }

    fn visit_macro_mut(&mut self, mac: &mut syn::Macro) {
        self.reject(Error::new_spanned(
            mac,
            "Patch cannot relocate opaque macro input in field types, errors, or generics; use an explicit type or expression",
        ));
    }
}

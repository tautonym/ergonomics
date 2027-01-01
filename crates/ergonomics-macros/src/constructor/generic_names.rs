//! Relocating a constructor must not let its parameters capture owner names.

use std::collections::HashSet;

use syn::ext::IdentExt;
use syn::visit_mut::{self, VisitMut};
use syn::{Error, ExprPath, GenericArgument, GenericParam, Generics, Path, Type, TypePath};

#[derive(Default)]
struct Names {
    types: HashSet<String>,
    values: HashSet<String>,
    bound_lifetimes: HashSet<String>,
}

fn root(path: &Path) -> Option<String> {
    path.leading_colon
        .is_none()
        .then(|| path.segments.first())
        .flatten()
        .map(|segment| segment.ident.unraw().to_string())
}

impl VisitMut for Names {
    fn visit_type_path_mut(&mut self, value: &mut TypePath) {
        if let Some(name) = root(&value.path) {
            self.types.insert(name);
        }
        visit_mut::visit_type_path_mut(self, value);
    }

    fn visit_generic_argument_mut(&mut self, argument: &mut GenericArgument) {
        // Rust resolves bare generic arguments as types or constants. Syn
        // represents both with Type::Path, so retain both possible namespaces.
        if let GenericArgument::Type(Type::Path(value)) = argument {
            if value.qself.is_none() && value.path.get_ident().is_some() {
                self.values
                    .insert(value.path.get_ident().unwrap().unraw().to_string());
            }
        }
        visit_mut::visit_generic_argument_mut(self, argument);
    }

    fn visit_expr_path_mut(&mut self, value: &mut ExprPath) {
        if let Some(name) = root(&value.path) {
            if value.qself.is_none() && value.path.segments.len() == 1 {
                self.values.insert(name);
            } else {
                self.types.insert(name);
            }
        }
        visit_mut::visit_expr_path_mut(self, value);
    }

    fn visit_trait_bound_mut(&mut self, value: &mut syn::TraitBound) {
        if let Some(name) = root(&value.path) {
            self.types.insert(name);
        }
        visit_mut::visit_trait_bound_mut(self, value);
    }

    fn visit_bound_lifetimes_mut(&mut self, value: &mut syn::BoundLifetimes) {
        for parameter in &value.lifetimes {
            if let GenericParam::Lifetime(parameter) = parameter {
                self.bound_lifetimes
                    .insert(parameter.lifetime.ident.to_string());
            }
        }
        visit_mut::visit_bound_lifetimes_mut(self, value);
    }
}

pub(super) fn check(owner: &Type, bounds: &Generics, method: &Generics) -> syn::Result<()> {
    let mut names = Names::default();
    names.visit_type_mut(&mut owner.clone());
    names.visit_generics_mut(&mut bounds.clone());
    for parameter in &method.params {
        let hidden = match parameter {
            GenericParam::Type(value) => names.types.contains(&value.ident.unraw().to_string()),
            GenericParam::Const(value) => names.values.contains(&value.ident.unraw().to_string()),
            GenericParam::Lifetime(value) => {
                if names
                    .bound_lifetimes
                    .contains(&value.lifetime.ident.to_string())
                {
                    return Err(Error::new_spanned(parameter,
                        "constructor method lifetime conflicts with an owner lifetime binder; rename the method lifetime"));
                }
                false
            }
        };
        if hidden {
            return Err(Error::new_spanned(parameter,
                "constructor method generic parameter hides part of the owner type or bounds; rename the parameter or qualify the owner path"));
        }
    }
    Ok(())
}

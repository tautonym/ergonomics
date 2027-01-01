//! Inspect generic dependencies in syntax positions, without name resolution.

use std::collections::{BTreeMap, BTreeSet};

use syn::ext::IdentExt;
use syn::visit_mut::{self, VisitMut};
use syn::{
    Error, Expr, GenericArgument, GenericParam, Generics, Lifetime, Path, Type, TypeParamBound,
};

#[derive(Default)]
pub(super) struct Names {
    pub types: BTreeMap<String, usize>,
    pub constants: BTreeMap<String, usize>,
    pub lifetimes: BTreeMap<String, usize>,
}

impl Names {
    pub fn new(generics: &Generics) -> Self {
        let mut names = Self::default();
        for (index, parameter) in generics.params.iter().enumerate() {
            match parameter {
                GenericParam::Type(value) => {
                    names.types.insert(value.ident.unraw().to_string(), index);
                }
                GenericParam::Const(value) => {
                    names
                        .constants
                        .insert(value.ident.unraw().to_string(), index);
                }
                GenericParam::Lifetime(value) => {
                    names
                        .lifetimes
                        .insert(value.lifetime.ident.unraw().to_string(), index);
                }
            }
        }
        names
    }

    pub fn inspect(&self, visit: impl FnOnce(&mut References<'_>)) -> syn::Result<BTreeSet<usize>> {
        let mut references = References {
            names: self,
            found: BTreeSet::new(),
            error: None,
        };
        visit(&mut references);
        match references.error {
            Some(error) => Err(error),
            None => Ok(references.found),
        }
    }

    pub fn ty(&self, ty: &Type) -> syn::Result<BTreeSet<usize>> {
        self.inspect(|visitor| visitor.visit_type_mut(&mut ty.clone()))
    }

    pub fn expression(&self, expression: &Expr) -> syn::Result<BTreeSet<usize>> {
        self.inspect(|visitor| visitor.visit_expr_mut(&mut expression.clone()))
    }

    pub fn bound(&self, bound: &TypeParamBound) -> syn::Result<BTreeSet<usize>> {
        self.inspect(|visitor| visitor.visit_type_param_bound_mut(&mut bound.clone()))
    }

    pub fn lifetime(&self, lifetime: &Lifetime) -> BTreeSet<usize> {
        self.lifetimes
            .get(&lifetime.ident.unraw().to_string())
            .copied()
            .into_iter()
            .collect()
    }
}

pub(super) struct References<'a> {
    names: &'a Names,
    found: BTreeSet<usize>,
    error: Option<Error>,
}

fn root(path: &Path) -> Option<String> {
    path.leading_colon
        .is_none()
        .then(|| path.segments.first().map(|s| s.ident.unraw().to_string()))
        .flatten()
}

impl References<'_> {
    fn include(&mut self, index: Option<usize>) {
        self.found.extend(index);
    }

    fn opaque(&mut self, tokens: impl quote::ToTokens) {
        let error = Error::new_spanned(
            tokens,
            "method generic-owner inference cannot inspect macros in owner arguments or bounds",
        );
        match &mut self.error {
            Some(previous) => previous.combine(error),
            None => self.error = Some(error),
        }
    }
}

impl VisitMut for References<'_> {
    fn visit_type_path_mut(&mut self, value: &mut syn::TypePath) {
        if let Some(name) = root(&value.path) {
            self.include(self.names.types.get(&name).copied());
        }
        visit_mut::visit_type_path_mut(self, value);
    }

    fn visit_expr_path_mut(&mut self, value: &mut syn::ExprPath) {
        if let Some(name) = root(&value.path) {
            self.include(self.names.constants.get(&name).copied());
            self.include(self.names.types.get(&name).copied());
        }
        visit_mut::visit_expr_path_mut(self, value);
    }

    fn visit_generic_argument_mut(&mut self, value: &mut GenericArgument) {
        // syn parses a bare const argument as a type until its declaration is known.
        if let GenericArgument::Type(Type::Path(path)) = value {
            if path.qself.is_none() && path.path.segments.len() == 1 {
                if let Some(name) = root(&path.path) {
                    self.include(self.names.constants.get(&name).copied());
                }
            }
        }
        visit_mut::visit_generic_argument_mut(self, value);
    }

    fn visit_lifetime_mut(&mut self, lifetime: &mut Lifetime) {
        self.include(
            self.names
                .lifetimes
                .get(&lifetime.ident.unraw().to_string())
                .copied(),
        );
    }

    fn visit_expr_macro_mut(&mut self, value: &mut syn::ExprMacro) {
        self.opaque(value);
    }

    fn visit_type_macro_mut(&mut self, value: &mut syn::TypeMacro) {
        self.opaque(value);
    }
}

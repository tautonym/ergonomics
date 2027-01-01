//! Select only directly written owner parameters; never infer through a bound.

use std::collections::BTreeSet;

use syn::ext::IdentExt;
use syn::visit_mut::{self, VisitMut};
use syn::{parse_quote, Error, Expr, GenericArgument, PathArguments, Stmt, Type, TypePath};

use super::names::Names;

pub(super) struct Selection {
    pub parameters: BTreeSet<usize>,
    pub lifetimes: bool,
}

pub(super) fn select(owner: &mut TypePath, names: &Names) -> syn::Result<Option<Selection>> {
    let arguments = &mut owner
        .path
        .segments
        .last_mut()
        .expect("validated owner")
        .arguments;
    let PathArguments::AngleBracketed(arguments) = arguments else {
        return Ok(None);
    };
    let mut selected = Selection {
        parameters: BTreeSet::new(),
        lifetimes: false,
    };
    for argument in &mut arguments.args {
        match argument {
            GenericArgument::Lifetime(lifetime) => {
                selected.lifetimes = true;
                if lifetime.ident == "static" {
                    continue;
                }
                let Some(index) = names.lifetimes.get(&lifetime.ident.unraw().to_string()) else {
                    return Err(Error::new_spanned(lifetime,
                        "method owner lifetimes require a named function lifetime parameter or 'static; replace '_ with a named lifetime"));
                };
                selected.parameters.insert(*index);
            }
            GenericArgument::Type(ty) => {
                if let Type::Path(path) = ty {
                    if path.qself.is_none() {
                        if let Some(ident) = path.path.get_ident() {
                            let name = ident.unraw().to_string();
                            if let Some(index) = names.types.get(&name) {
                                selected.parameters.insert(*index);
                                continue;
                            }
                            if let Some(index) = names.constants.get(&name) {
                                selected.parameters.insert(*index);
                                *argument = GenericArgument::Const(parse_quote!({ #ident }));
                                continue;
                            }
                        }
                    }
                }
                let mut shape = Shape {
                    names,
                    lifetimes: false,
                    error: None,
                };
                shape.visit_type_mut(&mut ty.clone());
                if let Some(error) = shape.error {
                    return Err(error);
                }
                selected.lifetimes |= shape.lifetimes;
                require_concrete(&*ty, &names.ty(ty)?)?;
            }
            GenericArgument::Const(expression) => {
                if let Expr::Path(path) = unwrapped(expression) {
                    if path.qself.is_none() {
                        if let Some(ident) = path.path.get_ident() {
                            if let Some(index) = names.constants.get(&ident.unraw().to_string()) {
                                selected.parameters.insert(*index);
                                *expression = parse_quote!({ #ident });
                                continue;
                            }
                        }
                    }
                }
                require_concrete(&*expression, &names.expression(expression)?)?;
            }
            _ => {
                return Err(Error::new_spanned(
                    argument,
                    "method owner arguments do not support associated bindings or constraints",
                ))
            }
        }
    }
    Ok(Some(selected))
}

fn require_concrete(tokens: impl quote::ToTokens, references: &BTreeSet<usize>) -> syn::Result<()> {
    if references.is_empty() {
        Ok(())
    } else {
        Err(Error::new_spanned(tokens,
            "method owner parameters must appear directly as generic arguments; nested generic uses and generic const expressions are unsupported"))
    }
}

fn unwrapped(mut expression: &Expr) -> &Expr {
    loop {
        expression = match expression {
            Expr::Paren(value) => &value.expr,
            Expr::Group(value) => &value.expr,
            Expr::Block(value) if value.label.is_none() && value.attrs.is_empty() => {
                match value.block.stmts.as_slice() {
                    [Stmt::Expr(inner, None)] => inner,
                    _ => return expression,
                }
            }
            _ => return expression,
        };
    }
}

struct Shape<'a> {
    names: &'a Names,
    lifetimes: bool,
    error: Option<Error>,
}

impl Shape<'_> {
    fn reject(&mut self, tokens: impl quote::ToTokens, message: &str) {
        if self.error.is_none() {
            self.error = Some(Error::new_spanned(tokens, message));
        }
    }
}

impl VisitMut for Shape<'_> {
    fn visit_type_impl_trait_mut(&mut self, value: &mut syn::TypeImplTrait) {
        self.reject(value,
            "method owner arguments require named types; replace impl Trait with a declared type parameter");
    }

    fn visit_type_path_mut(&mut self, value: &mut TypePath) {
        let generic_projection = value.path.leading_colon.is_none()
            && value.path.segments.len() > 1
            && value.path.segments.first().is_some_and(|segment| {
                self.names
                    .types
                    .contains_key(&segment.ident.unraw().to_string())
            });
        if value.qself.is_some() || generic_projection {
            self.reject(
                &*value,
                "method owner arguments do not support associated type projections",
            );
        }
        visit_mut::visit_type_path_mut(self, value);
    }

    fn visit_type_reference_mut(&mut self, value: &mut syn::TypeReference) {
        if value.lifetime.is_none() {
            self.reject(&*value,
                "method owner arguments require explicit lifetimes; use a direct owner lifetime parameter or 'static");
        }
        visit_mut::visit_type_reference_mut(self, value);
    }

    fn visit_lifetime_mut(&mut self, value: &mut syn::Lifetime) {
        self.lifetimes = true;
        if value.ident == "_" {
            self.reject(value,
                "method owner arguments require explicit lifetimes; use a direct owner lifetime parameter or 'static");
        }
    }

    // These are independent late-bound lifetime scopes inside a fixed type.
    fn visit_type_bare_fn_mut(&mut self, _: &mut syn::TypeBareFn) {}
    fn visit_parenthesized_generic_arguments_mut(
        &mut self,
        _: &mut syn::ParenthesizedGenericArguments,
    ) {
    }
}

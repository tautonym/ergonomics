//! Separate directly named owner parameters from operation-local parameters.

use syn::visit_mut::VisitMut;
use syn::{parse_quote, Error, FnArg, GenericParam, Generics, Signature, WherePredicate};

use super::receiver::Receiver;

mod bounds;
mod names;
mod output;
mod owner;

pub(super) struct Partition {
    pub owner: Generics,
    pub method: Generics,
    pub generic_owner: bool,
}

impl Partition {
    pub fn select(receiver: &mut Receiver, signature: &Signature) -> syn::Result<Self> {
        let names = names::Names::new(&signature.generics);
        let Some(selection) = owner::select(&mut receiver.owner, &names)? else {
            return Ok(Self {
                owner: Generics::default(),
                method: signature.generics.clone(),
                generic_owner: false,
            });
        };
        names.inspect(|visitor| visitor.visit_generics_mut(&mut signature.generics.clone()))?;
        if selection.lifetimes
            && matches!(&receiver.argument, FnArg::Receiver(value) if value.reference.is_none())
        {
            output::explicit_lifetimes(&signature.output)?;
        }
        let mut bounds = bounds::Bounds::new(&names, &selection.parameters);
        let mut owner = signature.generics.clone();
        let mut method = signature.generics.clone();
        owner.params.clear();
        method.params.clear();
        owner.where_clause = None;
        method.where_clause = None;
        for (index, parameter) in signature.generics.params.iter().enumerate() {
            if selection.parameters.contains(&index) {
                owner.params.push(owner_parameter(parameter, &mut bounds)?);
            } else {
                method.params.push(parameter.clone());
            }
        }
        if let Some(clause) = &signature.generics.where_clause {
            for predicate in &clause.predicates {
                bounds.predicate(predicate)?;
            }
        }
        finish(&mut owner, bounds.owner);
        finish(&mut method, bounds.method);
        Ok(Self {
            owner,
            method,
            generic_owner: true,
        })
    }
}

fn owner_parameter(
    parameter: &GenericParam,
    bounds: &mut bounds::Bounds<'_>,
) -> syn::Result<GenericParam> {
    let mut parameter = parameter.clone();
    match &mut parameter {
        GenericParam::Type(value) => {
            if value.default.is_some() {
                return Err(default_error(value));
            }
            let name = &value.ident;
            let mut owner_bounds = value.bounds.clone();
            owner_bounds.clear();
            let mut method_bounds = value.bounds.clone();
            method_bounds.clear();
            for bound in &value.bounds {
                if bounds.owner_only(&bounds.names.bound(bound)?) {
                    owner_bounds.push(bound.clone());
                } else {
                    method_bounds.push(bound.clone());
                }
            }
            if !method_bounds.is_empty() {
                bounds.method.push(parse_quote!(#name: #method_bounds));
            }
            value.bounds = owner_bounds;
            if value.bounds.is_empty() {
                value.colon_token = None;
            }
        }
        GenericParam::Lifetime(value) => {
            let lifetime = &value.lifetime;
            let mut owner_bounds = value.bounds.clone();
            owner_bounds.clear();
            let mut method_bounds = value.bounds.clone();
            method_bounds.clear();
            for bound in &value.bounds {
                if bounds.owner_only(&bounds.names.lifetime(bound)) {
                    owner_bounds.push(bound.clone());
                } else {
                    method_bounds.push(bound.clone());
                }
            }
            if !method_bounds.is_empty() {
                bounds.method.push(parse_quote!(#lifetime: #method_bounds));
            }
            value.bounds = owner_bounds;
            if value.bounds.is_empty() {
                value.colon_token = None;
            }
        }
        GenericParam::Const(value) => {
            if value.default.is_some() {
                return Err(default_error(value));
            }
            if !bounds.owner_only(&bounds.names.ty(&value.ty)?) {
                return Err(Error::new_spanned(
                    &value.ty,
                    "method owner const parameter types cannot depend on method parameters",
                ));
            }
        }
    }
    Ok(parameter)
}

fn default_error(tokens: impl quote::ToTokens) -> Error {
    Error::new_spanned(
        tokens,
        "method owner parameters do not support generic defaults",
    )
}

fn finish(generics: &mut Generics, predicates: Vec<WherePredicate>) {
    if generics.params.is_empty() {
        generics.lt_token = None;
        generics.gt_token = None;
    }
    if !predicates.is_empty() {
        generics.make_where_clause().predicates.extend(predicates);
    }
}

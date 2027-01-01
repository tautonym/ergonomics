//! Put each authored obligation in the scope of the parameters it mentions.

use std::collections::BTreeSet;

use syn::{Error, WherePredicate};

use super::names::Names;

pub(super) struct Bounds<'a> {
    pub names: &'a Names,
    pub selected: &'a BTreeSet<usize>,
    pub owner: Vec<WherePredicate>,
    pub method: Vec<WherePredicate>,
}

impl<'a> Bounds<'a> {
    pub fn new(names: &'a Names, selected: &'a BTreeSet<usize>) -> Self {
        Self {
            names,
            selected,
            owner: Vec::new(),
            method: Vec::new(),
        }
    }

    pub fn owner_only(&self, references: &BTreeSet<usize>) -> bool {
        references.is_subset(self.selected)
    }

    pub fn predicate(&mut self, predicate: &WherePredicate) -> syn::Result<()> {
        match predicate {
            WherePredicate::Type(value) => self.typed(value),
            WherePredicate::Lifetime(value) => {
                let base = self.owner_only(&self.names.lifetime(&value.lifetime));
                if value.bounds.is_empty() {
                    if base {
                        self.owner.push(predicate.clone());
                    } else {
                        self.method.push(predicate.clone());
                    }
                    return Ok(());
                }
                let mut owner = value.clone();
                let mut method = value.clone();
                owner.bounds.clear();
                method.bounds.clear();
                for bound in &value.bounds {
                    if base && self.owner_only(&self.names.lifetime(bound)) {
                        owner.bounds.push(bound.clone());
                    } else {
                        method.bounds.push(bound.clone());
                    }
                }
                if !owner.bounds.is_empty() {
                    self.owner.push(WherePredicate::Lifetime(owner));
                }
                if !method.bounds.is_empty() {
                    self.method.push(WherePredicate::Lifetime(method));
                }
                Ok(())
            }
            _ => Err(Error::new_spanned(
                predicate,
                "unsupported method generic-owner where predicate",
            )),
        }
    }

    fn typed(&mut self, value: &syn::PredicateType) -> syn::Result<()> {
        let base = self.owner_only(&self.names.ty(&value.bounded_ty)?);
        if value.bounds.is_empty() {
            if base {
                self.owner.push(WherePredicate::Type(value.clone()));
            } else {
                self.method.push(WherePredicate::Type(value.clone()));
            }
            return Ok(());
        }
        let mut owner = value.clone();
        let mut method = value.clone();
        owner.bounds.clear();
        method.bounds.clear();
        for bound in &value.bounds {
            if base && self.owner_only(&self.names.bound(bound)?) {
                owner.bounds.push(bound.clone());
            } else {
                method.bounds.push(bound.clone());
            }
        }
        if value.lifetimes.is_some() && !owner.bounds.is_empty() && !method.bounds.is_empty() {
            return Err(Error::new_spanned(value,
                "method cannot split a higher-ranked where predicate between owner and method scopes; write separate predicates"));
        }
        if !owner.bounds.is_empty() {
            self.owner.push(WherePredicate::Type(owner));
        }
        if !method.bounds.is_empty() {
            self.method.push(WherePredicate::Type(method));
        }
        Ok(())
    }
}

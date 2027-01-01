//! Consume selection annotations only at rustc's derive entry boundary.

use syn::{Attribute, Data, DeriveInput, Fields, GenericParam};

/// rustc selects derive members and expands cfg_attr before this call, retaining
/// plain cfg annotations on surviving members and generic parameters. Remove
/// those annotations before the raw engines validate their input. Do not use
/// this preparation for arbitrary syntax or attribute-macro input: neither has
/// the same compiler preprocessing guarantee.
pub(super) fn prepare(mut input: DeriveInput) -> DeriveInput {
    for parameter in &mut input.generics.params {
        selected(match parameter {
            GenericParam::Lifetime(parameter) => &mut parameter.attrs,
            GenericParam::Type(parameter) => &mut parameter.attrs,
            GenericParam::Const(parameter) => &mut parameter.attrs,
        });
    }
    match &mut input.data {
        Data::Struct(data) => fields(&mut data.fields),
        Data::Enum(data) => {
            for variant in &mut data.variants {
                selected(&mut variant.attrs);
                fields(&mut variant.fields);
            }
        }
        Data::Union(_) => {}
    }
    input
}

fn fields(fields: &mut Fields) {
    for field in fields {
        selected(&mut field.attrs);
    }
}

fn selected(attributes: &mut Vec<Attribute>) {
    // No predicate evaluation and no traversal into types, expressions, helper
    // arguments, or remaining cfg_attr. Raw engines keep their existing guards.
    attributes.retain(|attribute| !attribute.path().is_ident("cfg"));
}

#[cfg(test)]
#[path = "configured_tests.rs"]
mod tests;

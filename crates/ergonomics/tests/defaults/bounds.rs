use super::{NoDefault, Schema, TextSchema};
use std::marker::PhantomData;

trait Seed {
    fn seed() -> Self;
}

impl Seed for NoDefault {
    fn seed() -> Self {
        Self(23)
    }
}

#[derive(ergonomics::Default)]
#[default(bound(T: Seed))]
struct Node<T> {
    #[default(T::seed())]
    value: T,
    #[default(None)]
    next: Option<Box<Self>>,
}

#[test]
fn explicit_predicates_support_custom_recursive_defaults_without_default_on_t() {
    let node = Node::<NoDefault>::default();
    assert_eq!(node.value.0, 23);
    assert!(node.next.is_none());
}

#[derive(ergonomics::Default)]
#[default(bound())]
struct ExplicitlyUnbounded<T> {
    marker: PhantomData<T>,
    value: Option<T>,
}

#[test]
fn an_empty_bound_override_keeps_valid_complete_field_operations() {
    let value = ExplicitlyUnbounded::<NoDefault>::default();
    let _: PhantomData<NoDefault> = value.marker;
    assert!(value.value.is_none());
}

#[derive(ergonomics::Default)]
#[default(bound(S::Item: core::default::Default))]
struct ExplicitProjection<S>
where
    S: Schema,
{
    item: S::Item,
}

#[test]
fn explicit_projection_predicates_keep_original_declaration_bounds() {
    assert!(ExplicitProjection::<TextSchema>::default().item.is_empty());
}

use super::{assert_clone_and_copy, cloned, NoClone, Schema, SharedSchema};
use std::sync::Arc;

#[derive(ergonomics::Clone, ergonomics::Copy)]
struct Unit;

#[derive(ergonomics::Clone, ergonomics::Copy)]
struct EmptyNamed {}

#[derive(ergonomics::Clone, ergonomics::Copy)]
struct EmptyTuple();

#[derive(ergonomics::Clone, ergonomics::Copy)]
enum Never {}

#[test]
fn empty_shapes_and_an_uninhabited_enum_have_the_selected_traits() {
    assert_clone_and_copy::<Unit>();
    assert_clone_and_copy::<EmptyNamed>();
    assert_clone_and_copy::<EmptyTuple>();
    assert_clone_and_copy::<Never>();
    let _ = cloned(&Unit);
    let _ = cloned(&EmptyNamed {});
    let _ = cloned(&EmptyTuple());
}

#[derive(ergonomics::Clone)]
#[clone(bound(S::Value: core::clone::Clone))]
struct ExplicitProjection<S: Schema> {
    value: S::Value,
}

#[test]
fn explicit_bounds_accept_ordinary_associated_type_predicates() {
    let value = ExplicitProjection::<SharedSchema> {
        value: Arc::new(NoClone {
            text: String::from("explicit"),
        }),
    };
    let another = cloned(&value);
    assert!(Arc::ptr_eq(&value.value, &another.value));
}

#[derive(ergonomics::Clone)]
#[clone(bound())]
struct Unconditional<T: ?Sized>(Arc<T>);

#[test]
fn an_empty_bound_override_can_use_an_unconditional_field_implementation() {
    let handle = Unconditional(Arc::new(NoClone {
        text: String::from("no inferred predicates"),
    }));
    let another = cloned(&handle);
    assert!(Arc::ptr_eq(&handle.0, &another.0));
}

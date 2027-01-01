use super::{cloned, copied, NoClone, NumberSchema, Schema, SharedSchema};
use std::rc::Rc;
use std::sync::Arc;

#[derive(ergonomics::Clone)]
struct Shared<T: ?Sized>(Arc<T>);

#[test]
fn an_arc_handle_clones_without_requiring_its_payload_to_clone() {
    let handle = Shared(Arc::new(NoClone {
        text: String::from("retained"),
    }));
    let another = cloned(&handle);

    assert!(Arc::ptr_eq(&handle.0, &another.0));
    assert_eq!(Arc::strong_count(&handle.0), 2);
    assert_eq!(another.0.text, "retained");
}

#[derive(ergonomics::Clone)]
struct Local<T>(Rc<T>);

#[test]
fn an_rc_handle_preserves_the_original_allocation() {
    let handle = Local(Rc::new(NoClone {
        text: String::from("local"),
    }));
    let another = cloned(&handle);

    assert!(Rc::ptr_eq(&handle.0, &another.0));
    assert_eq!(Rc::strong_count(&handle.0), 2);
    assert_eq!(another.0.text, "local");
}

#[derive(ergonomics::Clone, ergonomics::Copy)]
struct Borrowed<'a, T: ?Sized, const N: usize> {
    value: &'a T,
    bytes: &'a [u8; N],
}

trait Label {
    fn label(&self) -> &str;
}

impl Label for NoClone {
    fn label(&self) -> &str {
        &self.text
    }
}

#[test]
fn a_borrowed_unsized_view_is_copy_without_clone_on_the_referent() {
    let payload = NoClone {
        text: String::from("borrowed"),
    };
    let bytes = [3, 5, 8];
    let view = Borrowed {
        value: &payload as &dyn Label,
        bytes: &bytes,
    };
    let (first, second) = copied(view);
    let third = cloned(&view);

    assert!(std::ptr::eq(first.value, second.value));
    assert!(std::ptr::eq(second.value, third.value));
    assert!(std::ptr::eq(third.bytes, &bytes));
    assert_eq!(third.value.label(), "borrowed");
}

#[derive(ergonomics::Clone)]
struct Projected<S: Schema> {
    value: S::Value,
}

#[derive(ergonomics::Clone, ergonomics::Copy)]
struct CopyProjection<S: Schema>(S::Value);

#[test]
fn associated_field_types_control_clone_and_copy_bounds() {
    let value = Projected::<SharedSchema> {
        value: Arc::new(NoClone {
            text: String::from("projected"),
        }),
    };
    let another = cloned(&value);
    assert!(Arc::ptr_eq(&value.value, &another.value));

    let (first, second) = copied(CopyProjection::<NumberSchema>(42));
    assert_eq!(first.0, second.0);
    assert_eq!(cloned(&first).0, 42);
}

#[derive(ergonomics::Clone)]
struct ArrayHandles<T, const N: usize> {
    values: [Arc<T>; N],
}

#[test]
fn const_generic_arrays_use_their_complete_field_contract() {
    let first = Arc::new(NoClone {
        text: String::from("first"),
    });
    let second = Arc::new(NoClone {
        text: String::from("second"),
    });
    let handles = ArrayHandles {
        values: [Arc::clone(&first), Arc::clone(&second)],
    };
    let another = cloned(&handles);
    assert!(Arc::ptr_eq(&handles.values[0], &another.values[0]));
    assert!(Arc::ptr_eq(&handles.values[1], &another.values[1]));
    assert_eq!(Arc::strong_count(&first), 3);
    assert_eq!(Arc::strong_count(&second), 3);
}

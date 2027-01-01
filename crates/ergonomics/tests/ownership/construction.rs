use super::{cloned, NoClone};
use std::cell::Cell;
use std::sync::Arc;

#[derive(ergonomics::Clone)]
struct Validated<'a, T> {
    value: T,
    calls: &'a Cell<usize>,
}

#[ergonomics::builder]
impl<'a, T> Validated<'a, T> {
    #[builder]
    fn checked(value: T, calls: &'a Cell<usize>) -> Self {
        calls.set(calls.get() + 1);
        Self { value, calls }
    }
}

#[test]
fn cloning_a_constructed_value_does_not_repeat_its_constructor() {
    let calls = Cell::new(0);
    let value = Validated::builder()
        .value(Arc::new(NoClone {
            text: String::from("checked"),
        }))
        .calls(&calls)
        .build();
    assert_eq!(calls.get(), 1);
    let another = cloned(&value);
    assert_eq!(calls.get(), 1);
    assert!(Arc::ptr_eq(&value.value, &another.value));
    assert!(std::ptr::eq(value.calls, another.calls));
}

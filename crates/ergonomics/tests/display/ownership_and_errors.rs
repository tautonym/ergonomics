use super::{Number, TupleLine};
use ergonomics::Display;
use std::cell::Cell;
use std::fmt::{self, Write};
use std::rc::Rc;

struct Resource {
    text: Box<str>,
    drops: Rc<Cell<usize>>,
}

impl fmt::Display for Resource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}

impl Drop for Resource {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[derive(Display)]
#[display("resource {resource}")]
struct ResourceMessage {
    resource: Resource,
}

impl Drop for ResourceMessage {
    fn drop(&mut self) {}
}

#[test]
fn formatting_borrows_non_clone_payloads_without_changing_drop_behavior() {
    let drops = Rc::new(Cell::new(0));
    let message = ResourceMessage {
        resource: Resource {
            text: String::from("retained").into_boxed_str(),
            drops: Rc::clone(&drops),
        },
    };
    let allocation = message.resource.text.as_ptr();
    assert_eq!(message.to_string(), "resource retained");
    assert_eq!(message.to_string(), "resource retained");
    assert_eq!(message.resource.text.as_ptr(), allocation);
    assert_eq!(drops.get(), 0);
    drop(message);
    assert_eq!(drops.get(), 1);
}

struct RejectWrites;

impl Write for RejectWrites {
    fn write_str(&mut self, _text: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}

#[test]
fn formatter_errors_are_propagated_to_the_caller() {
    let mut output = RejectWrites;
    assert!(write!(&mut output, "{}", TupleLine('A', 1)).is_err());
    assert!(write!(&mut output, "{}", Number(1)).is_err());
}

#[derive(Display)]
enum Never {}

#[test]
fn empty_enums_implement_display_without_fabricating_a_value() {
    fn requires_display<T: fmt::Display>() {}
    requires_display::<Never>();
}

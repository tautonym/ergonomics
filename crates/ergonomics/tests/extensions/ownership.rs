use std::{cell::RefCell, rc::Rc};

struct Token {
    name: &'static str,
    bytes: Vec<u8>,
    drops: Rc<RefCell<Vec<&'static str>>>,
}

impl Drop for Token {
    fn drop(&mut self) {
        self.drops.borrow_mut().push(self.name);
    }
}

fn token(name: &'static str, drops: &Rc<RefCell<Vec<&'static str>>>) -> Token {
    Token {
        name,
        bytes: name.as_bytes().to_vec(),
        drops: Rc::clone(drops),
    }
}

#[ergonomics::extension(OwnedSequenceExt)]
impl<T> Vec<T> {
    fn selected(mut self, index: usize) -> T {
        self.remove(index)
    }

    fn accepted(self, accept: impl FnOnce(&[T]) -> bool) -> Result<Self, Self>
    where
        Self: Sized,
    {
        if accept(&self) {
            Ok(self)
        } else {
            Err(self)
        }
    }

    fn replace_first(&mut self, mut incoming: T) -> T {
        std::mem::swap(&mut self[0], &mut incoming);
        incoming
    }
}

#[test]
fn a_consuming_receiver_moves_the_selected_value_and_drops_the_rest_once() {
    let drops = Rc::new(RefCell::new(Vec::new()));
    let values = vec![
        token("first", &drops),
        token("selected", &drops),
        token("last", &drops),
    ];
    let original = values[1].bytes.as_ptr();
    let selected = values.selected(1);
    assert_eq!(selected.bytes.as_ptr(), original);
    assert_eq!(*drops.borrow(), ["first", "last"]);
    drop(selected);
    assert_eq!(*drops.borrow(), ["first", "last", "selected"]);
}

#[test]
fn a_checked_consuming_operation_keeps_the_rejected_owner_intact() {
    let drops = Rc::new(RefCell::new(Vec::new()));
    let values = vec![token("retained", &drops)];
    let allocation = values.as_ptr();
    let payload = values[0].bytes.as_ptr();
    let mut observed = Vec::new();
    let values = values
        .accepted(|items| {
            observed.push(items[0].name);
            false
        })
        .err()
        .expect("the predicate rejects the original owner");
    assert_eq!(observed, ["retained"]);
    assert_eq!(values.as_ptr(), allocation);
    assert_eq!(values[0].bytes.as_ptr(), payload);
    assert!(drops.borrow().is_empty());
    drop(values);
    assert_eq!(*drops.borrow(), ["retained"]);
}

#[test]
fn parameter_mutability_is_retained_in_the_implementation_body() {
    let drops = Rc::new(RefCell::new(Vec::new()));
    let mut values = vec![token("old", &drops)];
    let replacement = token("new", &drops);
    let allocation = replacement.bytes.as_ptr();
    let old = values.replace_first(replacement);
    assert_eq!(values[0].name, "new");
    assert_eq!(values[0].bytes.as_ptr(), allocation);
    assert_eq!(old.name, "old");
    assert!(drops.borrow().is_empty());
    drop(old);
    drop(values);
    assert_eq!(*drops.borrow(), ["old", "new"]);
}

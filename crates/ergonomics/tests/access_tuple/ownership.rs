use core::cell::{Cell, RefCell};
use ergonomics::Access;
use std::rc::Rc;

struct Tracked(&'static str, Rc<RefCell<Vec<&'static str>>>);

impl Drop for Tracked {
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0);
    }
}

#[test]
fn projection_moves_selected_values_and_drops_other_fields_in_order() {
    #[derive(Access)]
    struct Envelope(Tracked, #[into(name = into_items)] Vec<Tracked>, Tracked);

    let drops = Rc::new(RefCell::new(Vec::new()));
    let owner = Envelope(
        Tracked("first", drops.clone()),
        vec![Tracked("payload", drops.clone())],
        Tracked("last", drops.clone()),
    );
    assert_eq!((owner.0 .0, owner.2 .0), ("first", "last"));
    let pointer = owner.1.as_ptr();
    let values = owner.into_items();
    assert_eq!(values.as_ptr(), pointer);
    assert_eq!(*drops.borrow(), ["first", "last"]);
    drop(values);
    assert_eq!(*drops.borrow(), ["first", "last", "payload"]);
}

#[test]
fn projection_does_not_call_an_available_clone() {
    struct CloneWouldPanic(u8);
    impl Clone for CloneWouldPanic {
        fn clone(&self) -> Self {
            panic!("projection must move, not clone")
        }
    }
    #[derive(Access)]
    struct Wrapper(#[into(name = into_inner)] CloneWouldPanic);

    assert_eq!(Wrapper(CloneWouldPanic(5)).into_inner().0, 5);
}

#[test]
fn extracting_a_copy_field_runs_the_owners_drop_normally() {
    #[derive(Access)]
    struct Owner(
        #[get(copy, name = number)]
        #[into(name = into_number)]
        u8,
        Rc<Cell<usize>>,
    );
    impl Drop for Owner {
        fn drop(&mut self) {
            self.1.set(self.1.get() + 1);
        }
    }

    let drops = Rc::new(Cell::new(0));
    let owner = Owner(7, drops.clone());
    assert_eq!(owner.number(), 7);
    assert_eq!(drops.get(), 0);
    assert_eq!(owner.into_number(), 7);
    assert_eq!(drops.get(), 1);
}

#[test]
fn projecting_a_borrow_keeps_the_referent_owned_by_the_caller() {
    #[derive(Access)]
    struct Wrapper<'a>(String, #[into(name = into_inner)] &'a str);

    let input = String::from("borrowed");
    let owner = Wrapper("metadata".into(), &input);
    assert_eq!(owner.0, "metadata");
    let value = owner.into_inner();
    assert_eq!(value.as_ptr(), input.as_ptr());
    assert_eq!(input, "borrowed");
}

use core::cell::Cell;
use core::ops::Deref;
use ergonomics::Access;
use std::rc::Rc;

struct Observed {
    text: String,
    calls: Rc<Cell<usize>>,
}

impl Deref for Observed {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        self.calls.set(self.calls.get() + 1);
        &self.text
    }
}

#[test]
fn deref_calls_the_selected_field_once() {
    #[derive(Access)]
    struct View(u8, #[get(deref, name = text)] Observed);

    let calls = Rc::new(Cell::new(0));
    let view = View(
        1,
        Observed {
            text: "bytes".into(),
            calls: calls.clone(),
        },
    );
    let text = view.text();
    assert_eq!(view.0, 1);
    assert_eq!(text, "bytes");
    assert_eq!(text.as_ptr(), view.1.text.as_ptr());
    assert_eq!(calls.get(), 1);
}

#[test]
fn optional_deref_calls_once_for_some_and_never_for_none() {
    #[derive(Access)]
    struct View(#[get(option_deref, name = text)] Option<Observed>);

    let calls = Rc::new(Cell::new(0));
    let present = View(Some(Observed {
        text: "optional".into(),
        calls: calls.clone(),
    }));
    assert_eq!(present.text(), Some("optional"));
    assert_eq!(calls.get(), 1);
    let absent = View(None);
    assert!(absent.text().is_none());
    assert_eq!(calls.get(), 1);
}

#[test]
fn clone_runs_exactly_one_authored_clone() {
    struct Counted {
        value: u8,
        calls: Rc<Cell<usize>>,
    }
    impl Clone for Counted {
        fn clone(&self) -> Self {
            self.calls.set(self.calls.get() + 1);
            Self {
                value: self.value,
                calls: self.calls.clone(),
            }
        }
    }
    #[derive(Access)]
    struct View(#[get(clone, name = retained)] Counted);

    let calls = Rc::new(Cell::new(0));
    let view = View(Counted {
        value: 9,
        calls: calls.clone(),
    });
    let retained = view.retained();
    assert_eq!(retained.value, view.0.value);
    assert_eq!(calls.get(), 1);
}

#[test]
fn optional_borrows_preserve_interior_mutability_and_identity() {
    #[derive(Access)]
    struct View(#[get(option_ref, name = value)] Option<Cell<u8>>);

    let view = View(Some(Cell::new(2)));
    let value = view.value().unwrap();
    assert!(core::ptr::eq(value, view.0.as_ref().unwrap()));
    value.set(8);
    assert_eq!(view.0.as_ref().unwrap().get(), 8);
}

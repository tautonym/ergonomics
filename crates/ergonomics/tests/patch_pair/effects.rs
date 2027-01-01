//! Dispatch avoids unrelated parsers and never converts an unknown value.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Input {
    text: &'static str,
    trace: Rc<RefCell<Vec<&'static str>>>,
}

impl AsRef<str> for Input {
    fn as_ref(&self) -> &str {
        self.trace.borrow_mut().push("as_ref");
        self.text
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        self.trace.borrow_mut().push("drop");
    }
}

static SELECTED: AtomicUsize = AtomicUsize::new(0);

fn selected(key: &'static str, text: &str) -> Result<u8, &'static str> {
    SELECTED.fetch_add(1, Ordering::SeqCst);
    assert_eq!(key, "SELECTED");
    text.parse().map_err(|_| key)
}

fn unrelated(_: &'static str, _: &str) -> Result<u8, &'static str> {
    panic!("an unrelated field parser must not run")
}

#[derive(ergonomics::Patch)]
#[patch(lookup(error = &'static str, pair))]
struct Config {
    #[patch(key = "FIRST", parse = unrelated)]
    first: u8,
    #[patch(key = "SELECTED", parse = selected)]
    selected: u8,
    #[patch(key = "LAST", parse = unrelated)]
    last: u8,
}

#[test]
fn unknown_values_are_only_dropped_and_matching_values_convert_and_parse_once() {
    let trace = Rc::new(RefCell::new(Vec::new()));
    let input = |text| Input {
        text,
        trace: Rc::clone(&trace),
    };
    assert!(ConfigPatch::try_from_pair("unknown", input("7"))
        .unwrap()
        .is_none());
    assert_eq!(*trace.borrow(), ["drop"]);
    assert_eq!(SELECTED.load(Ordering::SeqCst), 0);

    trace.borrow_mut().clear();
    let patch = {
        let dynamic_key = String::from("SELECTED");
        ConfigPatch::try_from_pair(&dynamic_key, input("7"))
            .unwrap()
            .unwrap()
    };
    assert_eq!(*trace.borrow(), ["as_ref", "drop"]);
    assert_eq!(SELECTED.load(Ordering::SeqCst), 1);
    let value = patch.apply(Config {
        first: 1,
        selected: 2,
        last: 3,
    });
    assert_eq!((value.first, value.selected, value.last), (1, 7, 3));

    trace.borrow_mut().clear();
    assert!(matches!(
        ConfigPatch::try_from_pair("SELECTED", input("bad")),
        Err("SELECTED")
    ));
    assert_eq!(*trace.borrow(), ["as_ref", "drop"]);
    assert_eq!(SELECTED.load(Ordering::SeqCst), 2);
}

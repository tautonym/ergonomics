use std::cell::RefCell;
use std::fmt::{self, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

pub struct Source<'a> {
    pub events: &'a RefCell<Vec<&'static str>>,
    pub first: bool,
    pub failure: u8,
}

pub struct Member<'a> {
    pub source: &'a Source<'a>,
    pub second: bool,
}

impl fmt::Debug for Member<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match (self.source.first, self.second) {
            (true, false) => "first-a",
            (true, true) => "first-b",
            (false, false) => "last-a",
            (false, true) => "last-b",
        };
        self.source.events.borrow_mut().push(name);
        if self.source.failure == 1 {
            return Err(fmt::Error);
        }
        assert_ne!(self.source.failure, 2, "selected member formatter panicked");
        formatter.write_str(name)
    }
}

pub struct View<'a> {
    pub source: &'a Source<'a>,
    pub a: Member<'a>,
    pub b: Member<'a>,
}

impl Drop for View<'_> {
    fn drop(&mut self) {
        self.source.events.borrow_mut().push(if self.source.first {
            "drop-first"
        } else {
            "drop-last"
        });
    }
}

pub fn summarize<'a>(source: &'a Source<'a>) -> View<'a> {
    source.events.borrow_mut().push(if source.first {
        "call-first"
    } else {
        "call-last"
    });
    View {
        source,
        a: Member {
            source,
            second: false,
        },
        b: Member {
            source,
            second: true,
        },
    }
}

#[derive(ergonomics::Debug)]
pub struct Ordered<'a> {
    #[debug(summary = summarize, flatten(b, a))]
    pub first: Source<'a>,
    #[debug(summary = summarize, rename = "tail")]
    pub last: Source<'a>,
}

impl fmt::Debug for View<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.source.events.borrow_mut().push("nested-view");
        formatter.write_str("nested")
    }
}

fn ordered<'a>(events: &'a RefCell<Vec<&'static str>>, failure: u8) -> Ordered<'a> {
    Ordered {
        first: Source {
            events,
            first: true,
            failure,
        },
        last: Source {
            events,
            first: false,
            failure: 0,
        },
    }
}

#[test]
fn flatten_calls_once_formats_selected_members_then_drops_before_next_field() {
    let events = RefCell::new(Vec::new());
    let value = ordered(&events, 0);
    assert_eq!(
        format!("{value:?}"),
        "Ordered { b: first-b, a: first-a, tail: nested }"
    );
    assert_eq!(
        *events.borrow(),
        [
            "call-first",
            "first-b",
            "first-a",
            "drop-first",
            "call-last",
            "nested-view",
            "drop-last"
        ]
    );
    assert!(core::ptr::eq(value.first.events, value.last.events));
    events.borrow_mut().clear();
    let view = summarize(&value.first);
    assert!(!view.a.second);
    assert!(view.b.second);
    drop(view);
    assert_eq!(*events.borrow(), ["call-first", "drop-first"]);
}

struct FailedWriter;

impl Write for FailedWriter {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}

#[test]
fn writer_error_preserves_callback_evaluation_and_view_drop_order() {
    let events = RefCell::new(Vec::new());
    let value = ordered(&events, 0);
    assert_eq!(write!(&mut FailedWriter, "{value:?}"), Err(fmt::Error));
    assert_eq!(
        *events.borrow(),
        ["call-first", "drop-first", "call-last", "drop-last"]
    );
}

#[test]
fn member_error_skips_later_formatting_but_retains_later_summary_evaluation() {
    let events = RefCell::new(Vec::new());
    let value = ordered(&events, 1);
    let mut output = String::new();
    assert_eq!(write!(&mut output, "{value:?}"), Err(fmt::Error));
    assert_eq!(
        *events.borrow(),
        [
            "call-first",
            "first-b",
            "drop-first",
            "call-last",
            "drop-last"
        ]
    );
}

#[test]
fn member_panic_drops_the_view_and_stops_later_fields() {
    let events = RefCell::new(Vec::new());
    let value = ordered(&events, 2);
    assert!(catch_unwind(AssertUnwindSafe(|| format!("{value:?}"))).is_err());
    assert_eq!(*events.borrow(), ["call-first", "first-b", "drop-first"]);
}

pub fn panic_summary<'a>(source: &'a Source<'a>) -> View<'a> {
    source.events.borrow_mut().push("callback-panic");
    panic!("summary callback panicked")
}

#[derive(ergonomics::Debug)]
pub struct Panicking<'a> {
    #[debug(summary = panic_summary, flatten(a, b))]
    pub first: Source<'a>,
    #[debug(summary = summarize)]
    pub last: Source<'a>,
}

#[test]
fn callback_panic_stops_later_flatten_groups() {
    let events = RefCell::new(Vec::new());
    let original = ordered(&events, 0);
    let value = Panicking {
        first: original.first,
        last: original.last,
    };
    assert!(catch_unwind(AssertUnwindSafe(|| format!("{value:?}"))).is_err());
    assert_eq!(*events.borrow(), ["callback-panic"]);
    assert!(core::ptr::eq(value.first.events, value.last.events));
    events.borrow_mut().clear();
    assert!(catch_unwind(AssertUnwindSafe(|| panic_summary(&value.first))).is_err());
    assert_eq!(*events.borrow(), ["callback-panic"]);
}

#[derive(ergonomics::Debug)]
pub enum Active<'a> {
    Selected {
        #[debug(summary = summarize, flatten(a, b))]
        source: Source<'a>,
    },
    Hidden(#[debug(skip)] Source<'a>),
    Idle,
}

#[test]
fn only_the_active_variant_runs_its_flatten_callback() {
    let events = RefCell::new(Vec::new());
    let hidden = Active::Hidden(Source {
        events: &events,
        first: false,
        failure: 2,
    });
    assert_eq!(format!("{hidden:?}"), "Hidden(..)");
    assert_eq!(format!("{:?}", Active::Idle), "Idle");
    assert!(events.borrow().is_empty());
    let selected = Active::Selected {
        source: Source {
            events: &events,
            first: true,
            failure: 0,
        },
    };
    assert_eq!(
        format!("{selected:?}"),
        "Selected { a: first-a, b: first-b }"
    );
    assert_eq!(
        *events.borrow(),
        ["call-first", "first-a", "first-b", "drop-first"]
    );
    if let Active::Hidden(source) = hidden {
        assert!(core::ptr::eq(source.events, &events));
    }
    if let Active::Selected { source } = selected {
        assert!(core::ptr::eq(source.events, &events));
    }
}

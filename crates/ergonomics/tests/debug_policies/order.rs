use std::cell::RefCell;
use std::fmt::{self, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

pub struct Source<'a> {
    pub events: &'a RefCell<Vec<&'static str>>,
    pub callback: &'static str,
    pub formatted: &'static str,
    pub dropped: &'static str,
}

pub struct View<'a>(&'a Source<'a>);

impl fmt::Debug for View<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.events.borrow_mut().push(self.0.formatted);
        formatter.write_str("view")
    }
}

impl Drop for View<'_> {
    fn drop(&mut self) {
        self.0.events.borrow_mut().push(self.0.dropped);
    }
}

fn summary<'a>(source: &'a Source<'a>) -> View<'a> {
    source.events.borrow_mut().push(source.callback);
    View(source)
}

pub struct Shown<'a>(pub &'a RefCell<Vec<&'static str>>);

impl fmt::Debug for Shown<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.borrow_mut().push("shown");
        formatter.write_str("shown")
    }
}

fn source<'a>(events: &'a RefCell<Vec<&'static str>>, first: bool) -> Source<'a> {
    Source {
        events,
        callback: if first { "call-first" } else { "call-last" },
        formatted: if first { "fmt-first" } else { "fmt-last" },
        dropped: if first { "drop-first" } else { "drop-last" },
    }
}

#[derive(ergonomics::Debug)]
pub struct Ordered<'a> {
    #[debug(summary = summary)]
    pub first: Source<'a>,
    #[debug(skip)]
    pub hidden: Source<'a>,
    pub shown: Shown<'a>,
    #[debug(summary = summary)]
    pub last: Source<'a>,
}

#[test]
fn callbacks_formatters_and_summary_drops_follow_field_order() {
    let events = RefCell::new(Vec::new());
    let value = Ordered {
        first: source(&events, true),
        hidden: source(&events, true),
        shown: Shown(&events),
        last: source(&events, false),
    };
    assert_eq!(
        format!("{value:?}"),
        "Ordered { first: view, shown: shown, last: view, .. }"
    );
    assert_eq!(
        *events.borrow(),
        [
            "call-first",
            "fmt-first",
            "drop-first",
            "shown",
            "call-last",
            "fmt-last",
            "drop-last"
        ]
    );
    assert!(core::ptr::eq(value.hidden.events, &events));
    assert!(core::ptr::eq(value.first.events, value.shown.0));
    assert!(core::ptr::eq(value.last.events, &events));
    events.borrow_mut().clear();
    drop(summary(&value.first));
    assert_eq!(*events.borrow(), ["call-first", "drop-first"]);
}

struct FailingWriter;

impl Write for FailingWriter {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}

#[test]
fn writer_failure_keeps_argument_evaluation_and_normal_temporary_drops() {
    let events = RefCell::new(Vec::new());
    let value = Ordered {
        first: source(&events, true),
        hidden: source(&events, true),
        shown: Shown(&events),
        last: source(&events, false),
    };
    assert_eq!(write!(&mut FailingWriter, "{value:?}"), Err(fmt::Error));
    assert_eq!(
        *events.borrow(),
        ["call-first", "drop-first", "call-last", "drop-last"]
    );
}

fn panic_summary(source: &Source<'_>) -> u8 {
    source.events.borrow_mut().push("panic");
    panic!("summary callback panic")
}

#[derive(ergonomics::Debug)]
pub struct Panicking<'a> {
    #[debug(summary = panic_summary)]
    pub first: Source<'a>,
    #[debug(summary = summary)]
    pub last: Source<'a>,
}

#[test]
fn callback_panics_stop_later_field_evaluation() {
    let events = RefCell::new(Vec::new());
    let value = Panicking {
        first: source(&events, true),
        last: source(&events, false),
    };
    let error = catch_unwind(AssertUnwindSafe(|| format!("{value:?}")));
    assert!(error.is_err());
    assert_eq!(*events.borrow(), ["panic"]);
    assert!(core::ptr::eq(value.last.events, &events));
    events.borrow_mut().clear();
    assert!(catch_unwind(AssertUnwindSafe(|| panic_summary(&value.first))).is_err());
    assert_eq!(*events.borrow(), ["panic"]);
}

#[derive(ergonomics::Debug)]
pub enum Active<'a> {
    Skipped(#[debug(skip)] Source<'a>),
    Selected(#[debug(summary = summary)] Source<'a>),
    Idle,
}

#[test]
fn only_the_active_variant_evaluates_summary_callbacks() {
    let events = RefCell::new(Vec::new());
    let skipped = Active::Skipped(source(&events, true));
    assert_eq!(format!("{skipped:?}"), "Skipped(..)");
    assert_eq!(format!("{:?}", Active::Idle), "Idle");
    assert!(events.borrow().is_empty());
    let selected = Active::Selected(source(&events, false));
    assert_eq!(format!("{selected:?}"), "Selected(view)");
    assert_eq!(*events.borrow(), ["call-last", "fmt-last", "drop-last"]);
    if let Active::Selected(value) = selected {
        assert!(core::ptr::eq(value.events, &events));
    }
    if let Active::Skipped(value) = skipped {
        assert!(core::ptr::eq(value.events, &events));
    }
}

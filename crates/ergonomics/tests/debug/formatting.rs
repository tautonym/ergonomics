use std::cell::RefCell;
use std::fmt::{self, Write};

pub struct Observed<'a> {
    pub name: &'static str,
    pub events: &'a RefCell<Vec<&'static str>>,
}

impl fmt::Debug for Observed<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.events.borrow_mut().push(self.name);
        f.write_str(self.name)
    }
}

#[derive(ergonomics::Debug)]
pub struct Ordered<'a> {
    pub first: Observed<'a>,
    #[debug(redact)]
    pub hidden: Observed<'a>,
    pub last: Observed<'a>,
}

#[test]
fn selected_formatters_run_once_in_declaration_order() {
    let events = RefCell::new(Vec::new());
    let value = Ordered {
        first: Observed {
            name: "first",
            events: &events,
        },
        hidden: Observed {
            name: "hidden",
            events: &events,
        },
        last: Observed {
            name: "last",
            events: &events,
        },
    };
    assert_eq!(
        format!("{value:?}"),
        "Ordered { first: first, hidden: \"[redacted]\", last: last }"
    );
    assert_eq!(*events.borrow(), ["first", "last"]);
    assert_eq!(value.hidden.name, "hidden");
    assert_eq!((value.first.name, value.last.name), ("first", "last"));
}

struct FailingWriter;

impl Write for FailingWriter {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}

#[test]
fn formatter_propagates_writer_failure() {
    let value = super::redaction::Credentials {
        token: super::redaction::Unformatted("CANARY".into()),
        attempts: 3,
    };
    assert_eq!(write!(&mut FailingWriter, "{value:?}"), Err(fmt::Error));
    assert_eq!(write!(&mut FailingWriter, "{value:#?}"), Err(fmt::Error));
}

pub struct Panics;

impl fmt::Debug for Panics {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("shown formatter panic");
    }
}

#[derive(ergonomics::Debug)]
pub struct ShownPanic(pub Panics);

#[test]
#[should_panic(expected = "shown formatter panic")]
fn shown_formatters_retain_their_panic_behavior() {
    let _ = format!("{:?}", ShownPanic(Panics));
}

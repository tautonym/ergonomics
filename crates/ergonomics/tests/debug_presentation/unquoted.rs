#![forbid(dead_code)]

use core::cell::Cell;
use core::fmt::{self, Write};
use core::ops::Deref;

struct Opaque;

#[derive(ergonomics::Debug)]
struct Raw<T: ?Sized>(#[debug(redact = "{token}\n\"quoted\"\\path", unquoted)] T);

struct Literal(&'static str);

impl fmt::Debug for Literal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

struct Expected;

impl fmt::Debug for Expected {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("Raw")
            .field(&Literal("{token}\n\"quoted\"\\path"))
            .finish()
    }
}

#[test]
fn literal_markers_preserve_braces_quotes_newlines_and_unsized_payloads() {
    let value: Box<Raw<[Opaque]>> = Box::new(Raw([Opaque, Opaque]));
    assert_eq!(format!("{value:?}"), "Raw({token}\n\"quoted\"\\path)");
    assert_eq!(format!("{value:?}"), format!("{:?}", Expected));
    assert_eq!(format!("{value:#?}"), format!("{:#?}", Expected));
    assert_eq!(format!("{value:#X?}"), format!("{:#X?}", Expected));
    assert_eq!(value.0.len(), 2);
}

struct Trap<'a>(&'a Cell<[usize; 3]>);

impl Trap<'_> {
    fn record(&self, index: usize) {
        let mut counts = self.0.get();
        counts[index] += 1;
        self.0.set(counts);
    }
}

impl fmt::Debug for Trap<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.record(0);
        formatter.write_str("private Debug")
    }
}

impl fmt::Display for Trap<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.record(1);
        formatter.write_str("private Display")
    }
}

impl Deref for Trap<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        self.record(2);
        "private dereference"
    }
}

#[derive(ergonomics::Debug)]
#[debug(explicit, non_exhaustive)]
struct Secrets<T> {
    #[debug(redact, unquoted, rename = "token")]
    secret: T,
    #[debug(redact)]
    quoted: T,
}

#[test]
fn raw_redaction_renames_output_and_never_formats_or_dereferences_payloads() {
    let effects = Cell::new([0; 3]);
    let value = Secrets {
        secret: Trap(&effects),
        quoted: Trap(&effects),
    };
    assert_eq!(
        format!("{value:?}"),
        "Secrets { token: [redacted], quoted: \"[redacted]\", .. }"
    );
    assert_eq!(
        format!("{value:#?}"),
        "Secrets {\n    token: [redacted],\n    quoted: \"[redacted]\",\n    ..\n}"
    );
    let secret = &value.secret;
    let quoted = &value.quoted;
    assert!(core::ptr::eq(secret.0, quoted.0));
    assert_eq!(effects.get(), [0; 3]);
}

#[derive(ergonomics::Debug)]
enum Event<T> {
    Notification(#[debug(redact, unquoted)] T),
    Named {
        #[debug(unquoted, redact = "<hidden>", rename = "credential")]
        value: T,
    },
    Ready,
}

#[test]
fn enum_payloads_use_fixed_unquoted_markers_without_trait_bounds() {
    let notification = Event::Notification(Opaque);
    let named = Event::Named { value: Opaque };
    assert_eq!(format!("{notification:?}"), "Notification([redacted])");
    assert_eq!(format!("{named:?}"), "Named { credential: <hidden> }");
    assert_eq!(format!("{:?}", Event::<Opaque>::Ready), "Ready");
    if let Event::Notification(value) = notification {
        assert!(matches!(value, Opaque));
    }
    if let Event::Named { value } = named {
        assert!(matches!(value, Opaque));
    }
}

struct RejectMarker {
    prefix: String,
    rejected: bool,
}

impl Write for RejectMarker {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        if value == "[redacted]" {
            self.rejected = true;
            Err(fmt::Error)
        } else {
            self.prefix.push_str(value);
            Ok(())
        }
    }
}

#[test]
fn a_writer_failure_inside_an_unquoted_marker_propagates() {
    let value = Event::Notification(Opaque);
    let mut writer = RejectMarker {
        prefix: String::new(),
        rejected: false,
    };
    assert!(write!(&mut writer, "{value:?}").is_err());
    assert!(writer.rejected);
    assert_eq!(writer.prefix, "Notification(");
    if let Event::Notification(payload) = value {
        assert!(matches!(payload, Opaque));
    }
}

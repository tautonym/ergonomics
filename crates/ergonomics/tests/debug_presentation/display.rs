#![forbid(dead_code)]

use core::cell::Cell;
use core::fmt::{self, Write};

struct Opaque;

#[derive(ergonomics::Display, ergonomics::Debug)]
#[display("[REDACTED]")]
#[debug(display)]
struct Secret<T>(T);

#[derive(ergonomics::Debug, ergonomics::Error)]
#[debug(display)]
enum Failure<E> {
    #[error("operation callback failed")]
    Application(E),
    #[error("operation closed")]
    Closed,
}

#[test]
fn forwarding_composes_with_display_and_error_without_generic_payload_traits() {
    let secret = Secret(Opaque);
    assert_eq!(format!("{secret:?}"), "[REDACTED]");
    assert_eq!(format!("{secret:#?}"), format!("{secret:#}"));
    assert!(matches!(secret.0, Opaque));
    let error = Failure::Application(Opaque);
    assert_eq!(format!("{error:?}"), "operation callback failed");
    assert_eq!(format!("{error:#?}"), format!("{error:#}"));
    assert!(core::error::Error::source(&error).is_none());
    assert_eq!(
        format!("{:?}", Failure::<Opaque>::Closed),
        "operation closed"
    );
    if let Failure::Application(value) = error {
        assert!(matches!(value, Opaque));
    }
}

#[derive(ergonomics::Debug)]
#[debug(display)]
struct Flags<'a> {
    calls: &'a Cell<usize>,
}

impl fmt::Display for Flags<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.calls.set(self.calls.get() + 1);
        write!(
            formatter,
            "alternate={}; width={:?}; precision={:?}; fill={}; align={:?}; plus={}; minus={}; zero={}",
            formatter.alternate(),
            formatter.width(),
            formatter.precision(),
            formatter.fill(),
            formatter.align(),
            formatter.sign_plus(),
            formatter.sign_minus(),
            formatter.sign_aware_zero_pad(),
        )
    }
}

#[test]
fn the_original_formatter_and_one_display_call_are_forwarded() {
    let calls = Cell::new(0);
    let value = Flags { calls: &calls };
    let actual = format!("{value:*>+#012.3?}");
    assert_eq!(calls.get(), 1);
    let expected = format!("{value:*>+#012.3}");
    assert_eq!(actual, expected);
    assert_eq!(calls.get(), 2);
    assert!(actual.contains("alternate=true; width=Some(12); precision=Some(3)"));
    assert!(actual.contains("fill=*; align=Some(Right); plus=true; minus=false; zero=true"));
}

#[derive(ergonomics::Debug)]
#[debug(display)]
struct Padded<'a>(&'a str);

impl fmt::Display for Padded<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(self.0)
    }
}

#[test]
fn padding_and_precision_are_applied_by_the_authored_display_implementation() {
    let value = Padded("secret");
    assert_eq!(format!("{value:*>8.3?}"), "*****sec");
    assert_eq!(format!("{value:*>8.3?}"), format!("{value:*>8.3}"));
}

struct RefusingWriter {
    writes: usize,
}

impl Write for RefusingWriter {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        self.writes += 1;
        Err(fmt::Error)
    }
}

#[test]
fn display_errors_are_propagated_without_retrying() {
    let calls = Cell::new(0);
    let value = Flags { calls: &calls };
    let mut writer = RefusingWriter { writes: 0 };
    assert!(write!(&mut writer, "{value:?}").is_err());
    assert_eq!(calls.get(), 1);
    assert_eq!(writer.writes, 1);
}

#[derive(ergonomics::Debug)]
#[debug(display)]
struct Unsized<T: ?Sized>(T);

impl<T: ?Sized> fmt::Display for Unsized<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("opaque tail")
    }
}

#[test]
fn display_mode_accepts_unsized_owners_without_debug_on_their_payload() {
    let value: Box<Unsized<[Opaque]>> = Box::new(Unsized([Opaque, Opaque]));
    assert_eq!(format!("{value:?}"), "opaque tail");
    assert_eq!(value.0.len(), 2);
}

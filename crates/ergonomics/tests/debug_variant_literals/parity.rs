#![forbid(dead_code)]

use core::fmt::{self, Write};

struct Opaque;

#[derive(ergonomics::Debug)]
enum PgTls<T> {
    VerifyFull,
    #[debug(literal = "VerifyFullWithRoot([redacted])")]
    VerifyFullWithRoot(T),
    PlaintextLoopback,
}

struct TlsExpected<'a, T>(&'a PgTls<T>);

impl<T> fmt::Debug for TlsExpected<'_, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self.0 {
            PgTls::VerifyFull => "VerifyFull",
            PgTls::VerifyFullWithRoot(_) => "VerifyFullWithRoot([redacted])",
            PgTls::PlaintextLoopback => "PlaintextLoopback",
        })
    }
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
enum PgListenEvent<T> {
    Connected,
    #[debug(literal = "Notification([redacted])")]
    Notification(T),
    Gap,
    Reconnected,
    ConnectionFailed,
}

struct EventExpected<'a, T>(&'a PgListenEvent<T>);

impl<T> fmt::Debug for EventExpected<'_, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self.0 {
            PgListenEvent::Connected => "Connected",
            PgListenEvent::Notification(_) => "Notification([redacted])",
            PgListenEvent::Gap => "Gap",
            PgListenEvent::Reconnected => "Reconnected",
            PgListenEvent::ConnectionFailed => "ConnectionFailed",
        })
    }
}

fn same_format(actual: &impl fmt::Debug, expected: &impl fmt::Debug) {
    assert_eq!(format!("{actual:?}"), format!("{expected:?}"));
    assert_eq!(format!("{actual:#?}"), format!("{expected:#?}"));
    assert_eq!(format!("{actual:>60.3?}"), format!("{expected:>60.3?}"));
    assert_eq!(
        format!("{actual:*^#60.3X?}"),
        format!("{expected:*^#60.3X?}")
    );
    assert_eq!(
        format!("{actual:+#060.3x?}"),
        format!("{expected:+#060.3x?}")
    );
}

#[test]
fn tls_literals_preserve_all_handwritten_formats() {
    for value in [
        PgTls::VerifyFull,
        PgTls::VerifyFullWithRoot(Opaque),
        PgTls::PlaintextLoopback,
    ] {
        same_format(&value, &TlsExpected(&value));
        assert!(!format!("{value:#?}").contains('\n'));
        if let PgTls::VerifyFullWithRoot(payload) = value {
            assert!(matches!(payload, Opaque));
        }
    }
}

#[test]
fn listener_literals_preserve_all_handwritten_formats() {
    for value in [
        PgListenEvent::Connected,
        PgListenEvent::Notification(Opaque),
        PgListenEvent::Gap,
        PgListenEvent::Reconnected,
        PgListenEvent::ConnectionFailed,
    ] {
        same_format(&value, &EventExpected(&value));
        assert!(!format!("{value:#?}").contains('\n'));
        if let PgListenEvent::Notification(payload) = value {
            assert!(matches!(payload, Opaque));
        }
    }
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
enum Shapes<T> {
    #[debug(literal = "{payload}\n\"紫\"\\path")]
    Named { payload: T },
    #[debug(literal = "")]
    EmptyTuple(),
    #[debug(literal = "{empty}")]
    EmptyNamed {},
    #[debug(literal = "literal unit")]
    Unit,
}

#[test]
fn all_variant_shapes_write_the_literal_without_interpolation_or_escaping() {
    let value = Shapes::Named { payload: Opaque };
    assert_eq!(format!("{value:?}"), "{payload}\n\"紫\"\\path");
    assert_eq!(format!("{value:#?}"), "{payload}\n\"紫\"\\path");
    assert_eq!(format!("{:?}", Shapes::<Opaque>::EmptyTuple()), "");
    assert_eq!(format!("{:#?}", Shapes::<Opaque>::EmptyNamed {}), "{empty}");
    assert_eq!(format!("{:#?}", Shapes::<Opaque>::Unit), "literal unit");
    if let Shapes::Named { payload } = value {
        assert!(matches!(payload, Opaque));
    }
}

#[derive(Default)]
struct Reject {
    writes: Vec<String>,
}

impl Write for Reject {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        self.writes.push(value.to_owned());
        Err(fmt::Error)
    }
}

#[test]
fn literal_writer_errors_match_the_handwritten_single_write() {
    let value = PgListenEvent::Notification(Opaque);
    let expected = EventExpected(&value);
    let mut actual_writer = Reject::default();
    let mut expected_writer = Reject::default();
    assert_eq!(
        write!(&mut actual_writer, "{value:#60.2?}"),
        write!(&mut expected_writer, "{expected:#60.2?}")
    );
    assert_eq!(actual_writer.writes, ["Notification([redacted])"]);
    assert_eq!(actual_writer.writes, expected_writer.writes);
    let mut compact_writer = Reject::default();
    assert_eq!(write!(&mut compact_writer, "{value:?}"), Err(fmt::Error));
    assert_eq!(compact_writer.writes, actual_writer.writes);
    if let PgListenEvent::Notification(payload) = value {
        assert!(matches!(payload, Opaque));
    }
}

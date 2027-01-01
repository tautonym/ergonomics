//! Variant literals follow the selected enum, fields, and formatting policies.

#![forbid(dead_code, unsafe_code)]
#![deny(warnings, unreachable_pub, missing_docs)]

struct Opaque;

#[cfg(feature = "telemetry")]
fn observed(events: &[u8; 2]) -> usize {
    events.len()
}

#[derive(ease::Debug)]
#[debug(explicit)]
enum Event<T> {
    #[cfg_attr(feature = "compression", debug(literal = "compressed([redacted])"))]
    #[cfg_attr(
        not(feature = "compression"),
        debug(literal = "Notification([redacted])")
    )]
    Notification(
        T,
        #[cfg(feature = "telemetry")] T,
        #[cfg(any())]
        #[debug(show)]
        MissingType,
    ),
    Native {
        #[debug(show)]
        code: u8,
        #[cfg(feature = "telemetry")]
        #[debug(summary = observed, rename = "observed")]
        events: [u8; 2],
    },
    #[cfg(any())]
    #[debug(unknown_policy)]
    Disabled(MissingType),
}

#[derive(ease::Debug)]
#[debug(explicit)]
enum Mode {
    #[cfg_attr(feature = "compression", debug(literal = "opaque mode"))]
    Value(#[cfg_attr(not(feature = "compression"), debug(show))] u8),
}

#[derive(ease::Debug)]
#[cfg_attr(feature = "telemetry", debug(named, non_exhaustive))]
enum Shape<T> {
    #[cfg(not(feature = "telemetry"))]
    #[debug(literal = "opaque shape")]
    Hidden(T),
    #[cfg(feature = "telemetry")]
    Native(#[debug(omit)] T),
}

/// Conditional fields do not contribute bounds or field policies to a literal.
pub fn notification() -> impl core::fmt::Debug {
    let value = Event::Notification(
        Opaque,
        #[cfg(feature = "telemetry")]
        Opaque,
    );
    if let Event::Notification(payload, ..) = &value {
        assert!(matches!(payload, Opaque));
    }
    #[cfg(feature = "telemetry")]
    if let Event::Notification(_, observer) = &value {
        assert!(matches!(observer, Opaque));
    }
    value
}

/// Native callback policies retain their selected field alignment and bounds.
pub fn native() -> impl core::fmt::Debug {
    let value = Event::<Opaque>::Native {
        code: 7,
        #[cfg(feature = "telemetry")]
        events: [1, 2],
    };
    if let Event::Native { code, .. } = &value {
        assert_eq!(*code, 7);
    }
    #[cfg(feature = "telemetry")]
    if let Event::Native { events, .. } = &value {
        assert_eq!(events.len(), 2);
    }
    value
}

/// The same variant can select literal or field formatting as a feature changes.
pub fn mode() -> impl core::fmt::Debug {
    let value = Mode::Value(9);
    let Mode::Value(code) = &value;
    assert_eq!(*code, 9);
    value
}

/// A shape option is checked against the selected native variants only.
pub fn shape() -> impl core::fmt::Debug {
    #[cfg(feature = "telemetry")]
    let value = Shape::Native(Opaque);
    #[cfg(not(feature = "telemetry"))]
    let value = Shape::Hidden(Opaque);
    #[cfg(feature = "telemetry")]
    let Shape::Native(payload) = &value;
    #[cfg(not(feature = "telemetry"))]
    let Shape::Hidden(payload) = &value;
    assert!(matches!(payload, Opaque));
    value
}

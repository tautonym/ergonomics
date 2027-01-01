//! Feature selection keeps named shapes, forwarding modes, and literal policies.

#![forbid(dead_code, unsafe_code)]
#![deny(warnings, unreachable_pub, missing_docs)]

struct Opaque {
    code: u8,
}

#[cfg(feature = "compression")]
struct Count {
    queued: u8,
}

#[cfg(feature = "compression")]
fn summary(value: &u8) -> Count {
    Count { queued: *value }
}

#[derive(ease::Debug)]
#[debug(named, explicit)]
struct Notifications(
    #[debug(skip)] Opaque,
    #[cfg(feature = "telemetry")]
    #[debug(omit)]
    Opaque,
    #[cfg(feature = "compression")]
    #[debug(summary = summary, flatten(queued))]
    u8,
    #[cfg(any())]
    #[debug(show)]
    MissingType,
);

#[derive(ease::Debug)]
#[debug(named)]
struct Silent(
    #[cfg(feature = "telemetry")]
    #[debug(omit)]
    Opaque,
);

#[derive(ease::Debug)]
#[cfg_attr(feature = "telemetry", debug(explicit))]
#[cfg_attr(not(feature = "telemetry"), debug(display))]
struct Operation {
    #[cfg_attr(feature = "telemetry", debug(show))]
    code: u8,
    #[cfg(any())]
    #[debug(unknown_policy)]
    missing: MissingType,
}

impl core::fmt::Display for Operation {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str("private operation")
    }
}

#[derive(ease::Debug)]
#[debug(explicit)]
struct Redacted {
    #[cfg_attr(feature = "compression", debug(redact = "[hidden]", unquoted))]
    #[cfg_attr(not(feature = "compression"), debug(redact = "[hidden]"))]
    value: Opaque,
    #[cfg(feature = "telemetry")]
    #[debug(omit)]
    observer: Opaque,
}

/// Keep the named tuple shape when the flattened summary is absent.
pub fn notifications() -> impl core::fmt::Debug {
    let value = Notifications(
        Opaque { code: 1 },
        #[cfg(feature = "telemetry")]
        Opaque { code: 2 },
        #[cfg(feature = "compression")]
        7,
    );
    assert_eq!(value.0.code, 1);
    #[cfg(feature = "telemetry")]
    assert_eq!(value.1.code, 2);
    #[cfg(all(feature = "compression", feature = "telemetry"))]
    assert_eq!(value.2, 7);
    #[cfg(all(feature = "compression", not(feature = "telemetry")))]
    assert_eq!(value.1, 7);
    value
}

/// An empty or silently hidden tuple uses the ordinary named finish.
pub fn silent() -> impl core::fmt::Debug {
    let value = Silent(
        #[cfg(feature = "telemetry")]
        Opaque { code: 3 },
    );
    #[cfg(feature = "telemetry")]
    assert_eq!(value.0.code, 3);
    value
}

/// Type and field policies are resolved together after cfg selection.
pub fn operation() -> impl core::fmt::Debug {
    let value = Operation { code: 4 };
    assert_eq!(value.code, 4);
    value
}

/// A feature can opt into an unquoted marker while preserving omission.
pub fn redacted() -> impl core::fmt::Debug {
    let value = Redacted {
        value: Opaque { code: 5 },
        #[cfg(feature = "telemetry")]
        observer: Opaque { code: 6 },
    };
    assert_eq!(value.value.code, 5);
    #[cfg(feature = "telemetry")]
    assert_eq!(value.observer.code, 6);
    value
}

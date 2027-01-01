//! Real feature combinations preserve silent fields and selected private callbacks.

#![forbid(dead_code, unsafe_code)]
#![deny(warnings, unreachable_pub, missing_docs)]

#[cfg(feature = "telemetry")]
struct Opaque(u8);
struct View {
    active: bool,
}
#[cfg(feature = "compression")]
struct Packed {
    bytes: u8,
}

#[cfg(feature = "telemetry")]
fn selected(value: &u8) -> View {
    View { active: *value > 0 }
}
#[cfg(not(feature = "telemetry"))]
fn selected(_: &u8) -> View {
    View { active: false }
}
#[cfg(feature = "compression")]
fn packed(value: &u8) -> Packed {
    Packed { bytes: *value }
}

#[derive(ease::Debug)]
#[debug(explicit)]
struct Registry(
    #[cfg(feature = "telemetry")]
    #[debug(omit)]
    Opaque,
    #[debug(summary = selected, flatten(active))] u8,
    #[cfg_attr(feature = "compression", debug(summary = packed, flatten(bytes)))]
    #[cfg_attr(not(feature = "compression"), debug(omit))]
    u8,
    #[cfg(any())]
    #[debug(summary = missing_callback, flatten(active))]
    MissingType,
);

#[derive(ease::Debug)]
#[debug(explicit)]
struct Client {
    #[debug(show)]
    limit: u8,
    #[cfg(feature = "telemetry")]
    #[debug(omit)]
    observer: Opaque,
}

#[derive(ease::Debug)]
struct Switched(#[cfg_attr(feature = "compression", debug(summary = packed, flatten(bytes)))] u8);

/// Build the selected registry without calling its summary directly.
pub fn registry() -> impl core::fmt::Debug {
    let value = Registry(
        #[cfg(feature = "telemetry")]
        Opaque(9),
        1,
        7,
    );
    #[cfg(feature = "telemetry")]
    {
        let observer = &value.0;
        assert_eq!((observer.0, value.1, value.2), (9, 1, 7));
    }
    #[cfg(not(feature = "telemetry"))]
    {
        assert_eq!((value.0, value.1), (1, 7));
    }
    value
}

/// Return a client whose diagnostic shape is independent of telemetry.
pub fn client() -> impl core::fmt::Debug {
    let value = Client {
        limit: 3,
        #[cfg(feature = "telemetry")]
        observer: Opaque(9),
    };
    assert_eq!(value.limit, 3);
    #[cfg(feature = "telemetry")]
    assert_eq!(value.observer.0, 9);
    value
}

/// Select ordinary tuple formatting or a flattened named view.
pub fn switched() -> impl core::fmt::Debug {
    let value = Switched(7);
    assert_eq!(value.0, 7);
    value
}

//! Literal variants compile with opaque payloads and only core formatting.

#![no_implicit_prelude]
#![forbid(dead_code, unsafe_code)]
#![deny(warnings, unreachable_pub, missing_docs)]

extern crate core;
extern crate ergonomics;

struct Opaque;

#[derive(ergonomics::Debug)]
#[debug(explicit)]
enum Event<'a, T: ?core::marker::Sized, const N: usize> {
    #[debug(literal = "Notification([redacted])")]
    Notification(&'a T),
    #[debug(literal = "{literal}")]
    Named {
        secret: &'a T,
        __ergonomics_debug_formatter0: &'a [u8; N],
    },
    Native {
        #[debug(show)]
        r#type: u8,
    },
    Ready,
}

/// Format literal and ordinary variants without adding payload bounds.
pub fn exercise(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let payload = [Opaque, Opaque];
    let bytes = [1, 2, 3];
    let notification: Event<'_, [Opaque], 3> = Event::Notification(&payload);
    let named = Event::Named {
        secret: &payload[..],
        __ergonomics_debug_formatter0: &bytes,
    };
    let native: Event<'_, [Opaque], 3> = Event::Native { r#type: 7 };
    let ready: Event<'_, [Opaque], 3> = Event::Ready;
    if let Event::Notification(value) = &notification {
        core::assert_eq!(value.len(), 2);
    }
    if let Event::Named {
        secret,
        __ergonomics_debug_formatter0,
    } = &named
    {
        core::assert_eq!(secret.len(), 2);
        core::assert_eq!(__ergonomics_debug_formatter0.len(), 3);
    }
    if let Event::Native { r#type } = &native {
        core::assert_eq!(*r#type, 7);
    }
    core::write!(
        writer,
        "{notification:#?}; {named:?}; {native:#?}; {ready:?}"
    )
}

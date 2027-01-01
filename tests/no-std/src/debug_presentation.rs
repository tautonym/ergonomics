//! New diagnostic modes need only core, including generic opaque payloads.

#![no_implicit_prelude]
#![forbid(dead_code, unsafe_code)]
#![deny(warnings, unreachable_pub, missing_docs)]

extern crate core;
extern crate ergonomics;

struct Opaque;

#[derive(ergonomics::Debug)]
#[debug(named, non_exhaustive)]
struct Handle<T: ?core::marker::Sized>(#[debug(omit)] T);

#[derive(ergonomics::Display, ergonomics::Debug)]
#[display("[REDACTED]")]
#[debug(display)]
struct Secret<T>(T);

#[derive(ergonomics::Error, ergonomics::Debug)]
#[debug(display)]
enum Failure<E> {
    #[error("operation callback failed")]
    Application(E),
    #[error("operation closed")]
    Closed,
}

#[derive(ergonomics::Debug)]
enum Event<T> {
    Notification(#[debug(redact, unquoted)] T),
    Named {
        #[debug(redact = "{literal}", unquoted, rename = "secret")]
        value: T,
    },
    Ready,
}

fn is_error(_: &impl core::error::Error) {}

/// Format each diagnostic mode through an authored core writer.
pub fn exercise(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let context = [Opaque, Opaque];
    let handle: Handle<&[Opaque]> = Handle(&context);
    let secret = Secret(Opaque);
    let failure = Failure::Application(Opaque);
    let closed = Failure::<Opaque>::Closed;
    let notification = Event::Notification(Opaque);
    let named = Event::Named { value: Opaque };
    let ready = Event::<Opaque>::Ready;
    core::assert_eq!(handle.0.len(), 2);
    core::assert!(core::matches!(secret.0, Opaque));
    if let Failure::Application(value) = &failure {
        core::assert!(core::matches!(value, Opaque));
    }
    if let Event::Notification(value) = &notification {
        core::assert!(core::matches!(value, Opaque));
    }
    if let Event::Named { value } = &named {
        core::assert!(core::matches!(value, Opaque));
    }
    is_error(&failure);
    is_error(&closed);
    core::write!(
        writer,
        "{handle:?}; {secret:?}; {failure:?}; {closed:?}; {notification:?}; {named:#?}; {ready:?}"
    )
}

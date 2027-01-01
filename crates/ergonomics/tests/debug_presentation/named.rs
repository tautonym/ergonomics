#![forbid(dead_code)]

use core::fmt;

struct Opaque;

#[derive(ergonomics::Debug)]
#[debug(named, explicit)]
struct Notification<T: ?Sized>(#[debug(skip)] T);

#[derive(ergonomics::Debug)]
#[debug(named)]
struct Silent<T: ?Sized>(#[debug(omit)] T);

#[derive(ergonomics::Debug)]
#[debug(named, non_exhaustive)]
struct Incomplete<T>(#[debug(omit)] T);

#[derive(ergonomics::Debug)]
#[debug(named)]
struct Empty();

struct Expected<'a> {
    name: &'a str,
    partial: bool,
}

impl fmt::Debug for Expected<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = formatter.debug_struct(self.name);
        if self.partial {
            builder.finish_non_exhaustive()
        } else {
            builder.finish()
        }
    }
}

#[test]
fn hidden_tuple_uses_native_named_formatting_without_payload_bounds() {
    let value: Box<Notification<[Opaque]>> = Box::new(Notification([Opaque, Opaque]));
    let expected = Expected {
        name: "Notification",
        partial: true,
    };
    assert_eq!(format!("{value:?}"), "Notification { .. }");
    assert_eq!(format!("{value:?}"), format!("{expected:?}"));
    assert_eq!(format!("{value:#?}"), format!("{expected:#?}"));
    assert_eq!(format!("{value:#x?}"), format!("{expected:#x?}"));
    assert_eq!(value.0.len(), 2);
}

#[test]
fn silent_and_empty_named_tuples_preserve_the_native_empty_finish() {
    let silent = Silent(Opaque);
    let incomplete = Incomplete(Opaque);
    let empty = Empty();
    assert_eq!(format!("{silent:?}"), "Silent");
    assert_eq!(format!("{silent:#?}"), "Silent");
    assert_eq!(format!("{empty:?}"), "Empty");
    let expected = Expected {
        name: "Incomplete",
        partial: true,
    };
    assert_eq!(format!("{incomplete:?}"), "Incomplete { .. }");
    assert_eq!(format!("{incomplete:#?}"), format!("{expected:#?}"));
    assert!(matches!(silent.0, Opaque));
    assert!(matches!(incomplete.0, Opaque));
}

struct Count {
    count: u8,
}

fn summary(value: &u8) -> Count {
    Count { count: *value }
}

#[derive(ergonomics::Debug)]
#[debug(named, non_exhaustive)]
enum Event<T> {
    Hidden(#[debug(skip)] T),
    Flattened(#[debug(summary = summary, flatten(count))] u8),
    Record { value: u8 },
    Ready,
    Empty(),
}

#[test]
fn named_enum_mode_keeps_unit_and_record_variants_and_flattened_labels() {
    let hidden = Event::Hidden(Opaque);
    let flattened = Event::<Opaque>::Flattened(7);
    let record = Event::<Opaque>::Record { value: 9 };
    assert_eq!(format!("{hidden:?}"), "Hidden { .. }");
    assert_eq!(format!("{flattened:?}"), "Flattened { count: 7, .. }");
    assert_eq!(format!("{record:?}"), "Record { value: 9, .. }");
    assert_eq!(format!("{:?}", Event::<Opaque>::Ready), "Ready");
    assert_eq!(format!("{:?}", Event::<Opaque>::Empty()), "Empty { .. }");
    if let Event::Hidden(value) = hidden {
        assert!(matches!(value, Opaque));
    }
    if let Event::Flattened(value) = flattened {
        assert_eq!(value, 7);
    }
    if let Event::Record { value } = record {
        assert_eq!(value, 9);
    }
}

#[derive(ergonomics::Debug)]
struct Ordinary<T>(#[debug(skip)] T);

#[derive(ergonomics::Debug)]
struct Automatic(#[debug(summary = summary, flatten(count))] u8);

#[test]
fn the_new_mode_leaves_default_tuple_and_automatic_flatten_shapes_unchanged() {
    let ordinary = Ordinary(Opaque);
    let automatic = Automatic(4);
    assert_eq!(format!("{ordinary:?}"), "Ordinary(..)");
    assert_eq!(format!("{automatic:?}"), "Automatic { count: 4 }");
    assert!(matches!(ordinary.0, Opaque));
    assert_eq!(automatic.0, 4);
}

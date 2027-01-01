//! Private summary callbacks work without prelude, allocation or lint allowances.

#![no_implicit_prelude]
#![forbid(dead_code, unsafe_code)]
#![deny(warnings, unreachable_pub, missing_docs)]

extern crate core;
extern crate ergonomics;

struct Opaque;
struct Source<'a, T: ?core::marker::Sized, const N: core::primitive::usize> {
    context: &'a T,
    name: &'a core::primitive::str,
    bytes: [core::primitive::u8; N],
}

struct View<'a> {
    name: &'a core::primitive::str,
    count: core::primitive::usize,
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
struct Registry<'a, T: ?core::marker::Sized, const N: core::primitive::usize>(
    #[debug(summary = Self::summary, flatten(name, count))] Source<'a, T, N>,
    #[debug(omit)] Opaque,
);

impl<'a, T: ?core::marker::Sized, const N: core::primitive::usize> Registry<'a, T, N> {
    fn summary(source: &Source<'a, T, N>) -> View<'a> {
        View {
            name: source.name,
            count: source.bytes.len(),
        }
    }
}

fn borrow<'a, 'b>(view: &'b View<'a>) -> &'b View<'a> {
    view
}

#[derive(ergonomics::Debug)]
enum Event<'a> {
    Selected(#[debug(summary = borrow, flatten(name, count))] View<'a>),
    Hidden(#[debug(omit)] Opaque),
}

/// Exercise private summaries and silent fields through core formatting.
pub fn exercise(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let context = [Opaque, Opaque];
    let value: Registry<'_, [Opaque], 2> = Registry(
        Source {
            context: &context,
            name: "registry",
            bytes: [1, 2],
        },
        Opaque,
    );
    core::assert_eq!(value.0.context.len(), 2);
    core::assert_eq!(value.0.name, "registry");
    core::assert_eq!(value.0.bytes, [1, 2]);
    core::assert!(core::matches!(value.1, Opaque));
    let selected = Event::Selected(View {
        name: "event",
        count: 1,
    });
    let hidden = Event::Hidden(Opaque);
    if let Event::Selected(view) = &selected {
        core::assert_eq!((view.name, view.count), ("event", 1));
    }
    if let Event::Hidden(value) = &hidden {
        core::assert!(core::matches!(value, Opaque));
    }
    core::write!(writer, "{value:?}; {selected:?}; {hidden:?}")
}

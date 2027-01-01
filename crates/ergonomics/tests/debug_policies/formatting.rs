use std::fmt;

pub struct Number(pub u16);

fn number(value: &Number) -> u16 {
    value.0
}

#[derive(ergonomics::Debug)]
pub struct Summary {
    #[debug(summary = number)]
    pub value: Number,
    #[debug(skip)]
    pub hidden: (),
}

struct Expected(u16);

impl fmt::Debug for Expected {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Summary")
            .field("value", &self.0)
            .finish_non_exhaustive()
    }
}

#[test]
fn compact_pretty_and_numeric_debug_flags_match_standard_builders() {
    let value = Summary {
        value: Number(31),
        hidden: (),
    };
    let expected = Expected(number(&value.value));
    assert_eq!(format!("{value:?}"), format!("{expected:?}"));
    assert_eq!(format!("{value:#?}"), format!("{expected:#?}"));
    assert_eq!(format!("{value:x?}"), format!("{expected:x?}"));
    assert_eq!(format!("{value:#X?}"), format!("{expected:#X?}"));
    assert_eq!(format!("{value:20.3?}"), format!("{expected:20.3?}"));
    let _: () = value.hidden;
}

#[derive(ergonomics::Debug)]
pub struct Tuple(#[debug(summary = number)] pub Number, #[debug(skip)] pub ());

struct ExpectedTuple(u16);

impl fmt::Debug for ExpectedTuple {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("Tuple")
            .field(&self.0)
            .finish_non_exhaustive()
    }
}

#[test]
fn pretty_tuple_omissions_use_standard_nonexhaustive_formatting() {
    let value = Tuple(Number(23), ());
    assert_eq!(
        format!("{value:#?}"),
        format!("{:#?}", ExpectedTuple(number(&value.0)))
    );
    let _: () = value.1;
}

#[derive(Debug)]
struct Outer {
    inner: Summary,
}

#[test]
fn nested_pretty_formatting_retains_indentation_and_omission() {
    let outer = Outer {
        inner: Summary {
            value: Number(31),
            hidden: (),
        },
    };
    assert_eq!(
        format!("{outer:#?}"),
        "Outer {\n    inner: Summary {\n        value: 31,\n        ..\n    },\n}"
    );
    assert_eq!(outer.inner.value.0, 31);
}

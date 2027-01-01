use core::fmt;

#[derive(ergonomics::Debug)]
#[debug(explicit, non_exhaustive)]
pub struct Snapshot {
    #[debug(summary = Vec::len, rename = "keys")]
    pub values: Vec<()>,
}

#[test]
fn explicit_nonexhaustive_output_needs_no_skipped_storage_field() {
    let value = Snapshot {
        values: vec![(), ()],
    };
    assert_eq!(format!("{value:?}"), "Snapshot { keys: 2, .. }");
    assert_eq!(format!("{value:#?}"), "Snapshot {\n    keys: 2,\n    ..\n}");
    assert_eq!(value.values.len(), 2);
}

#[derive(ergonomics::Debug)]
#[debug(non_exhaustive)]
pub struct Tuple(pub u8);

#[test]
fn explicit_nonexhaustive_tuple_matches_native_formatting() {
    let value = Tuple(7);
    assert_eq!(format!("{value:?}"), "Tuple(7, ..)");
    assert_eq!(value.0, 7);
}

#[derive(ergonomics::Debug)]
#[debug(non_exhaustive)]
pub struct EmptyNamed {}

#[derive(ergonomics::Debug)]
#[debug(non_exhaustive)]
pub struct EmptyTuple();

#[test]
fn empty_named_and_tuple_shapes_keep_their_shape() {
    assert_eq!(format!("{:?}", EmptyNamed {}), "EmptyNamed { .. }");
    assert_eq!(format!("{:?}", EmptyTuple()), "EmptyTuple(..)");
}

#[derive(ergonomics::Debug)]
#[debug(non_exhaustive)]
pub enum State {
    Ready,
    Named { value: u8 },
    Tuple(u8),
    EmptyNamed {},
    EmptyTuple(),
}

#[test]
fn mixed_enum_preserves_unit_names_and_marks_each_payload_shape() {
    assert_eq!(format!("{:?}", State::Ready), "Ready");
    assert_eq!(
        format!("{:?}", State::Named { value: 4 }),
        "Named { value: 4, .. }"
    );
    assert_eq!(format!("{:?}", State::Tuple(8)), "Tuple(8, ..)");
    assert_eq!(format!("{:?}", State::EmptyNamed {}), "EmptyNamed { .. }");
    assert_eq!(format!("{:?}", State::EmptyTuple()), "EmptyTuple(..)");
    let named = State::Named { value: 4 };
    let tuple = State::Tuple(8);
    assert!(matches!(named, State::Named { value: 4 }));
    assert!(matches!(tuple, State::Tuple(8)));
}

#[derive(ergonomics::Debug)]
#[debug(non_exhaustive)]
pub struct Hidden {
    pub count: u8,
    #[debug(skip)]
    pub secret: (),
}

#[test]
fn skip_and_explicit_nonexhaustive_share_one_omission_marker() {
    let value = Hidden {
        count: 6,
        secret: (),
    };
    assert_eq!(format!("{value:?}"), "Hidden { count: 6, .. }");
    assert_eq!(value.count, 6);
    let _: () = value.secret;
}

#[non_exhaustive]
#[derive(ergonomics::Debug)]
pub struct PublicApi {
    pub value: u8,
}

#[test]
fn rust_api_nonexhaustive_does_not_request_diagnostic_omission() {
    let value = PublicApi { value: 9 };
    assert_eq!(format!("{value:?}"), "PublicApi { value: 9 }");
    assert_eq!(value.value, 9);
}

struct Outer(Snapshot);

impl fmt::Debug for Outer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Outer").field(&self.0).finish()
    }
}

#[test]
fn nested_pretty_output_preserves_indentation() {
    let value = Outer(Snapshot { values: vec![()] });
    assert_eq!(
        format!("{value:#?}"),
        "Outer(\n    Snapshot {\n        keys: 1,\n        ..\n    },\n)"
    );
}

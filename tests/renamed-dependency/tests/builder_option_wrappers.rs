//! Builder preserves optional fields forwarded through macro type fragments.

macro_rules! optional_record {
    ($field:ty) => {
        #[derive(ease::Builder)]
        struct Record {
            value: $field,
        }
    };
}

optional_record!(Option<u8>);

#[test]
fn forwarded_type_fragments_preserve_optional_setters() {
    assert_eq!(Record::builder().build().value, None);
    assert_eq!(Record::builder().value(7).build().value, Some(7));
    assert_eq!(
        Record::builder().maybe_value(Some(8)).build().value,
        Some(8)
    );
    assert_eq!(Record::builder().maybe_value(None).build().value, None);
}

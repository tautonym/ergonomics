#![deny(warnings)]
#![forbid(unsafe_code)]

trait Family {
    type Item;
    type View: ?Sized;
}

struct Payload(Vec<u8>);

struct TextFamily;

impl Family for TextFamily {
    type Item = Payload;
    type View = str;
}

#[derive(ergonomics::Builder)]
struct Record<'a, 'b, F>
where
    F: Family,
    F::View: AsRef<str>,
{
    first: F::Item,
    second: F::Item,
    #[builder(default)]
    fallback: F::Item,
    primary: &'a F::View,
    mirror: &'a F::View,
    suffix: &'b F::View,
}

#[test]
fn repeated_associated_types_keep_distinct_values_and_unsized_borrows() {
    let primary = String::from("topic");
    let suffix = String::from("suffix");
    let first = vec![1, 2];
    let second = vec![3, 4];
    let fallback = vec![5, 6];
    let allocations = [first.as_ptr(), second.as_ptr(), fallback.as_ptr()];

    let record = Record::<TextFamily>::builder()
        .second(Payload(second))
        .primary(primary.as_str())
        .fallback(Payload(fallback))
        .suffix(suffix.as_str())
        .first(Payload(first))
        .mirror(primary.as_str())
        .build();

    assert_eq!(record.first.0, [1, 2]);
    assert_eq!(record.second.0, [3, 4]);
    assert_eq!(record.fallback.0, [5, 6]);
    assert_eq!(
        [
            record.first.0.as_ptr(),
            record.second.0.as_ptr(),
            record.fallback.0.as_ptr(),
        ],
        allocations
    );
    assert!(std::ptr::eq(record.primary, primary.as_str()));
    assert!(std::ptr::eq(record.mirror, primary.as_str()));
    assert!(std::ptr::eq(record.suffix, suffix.as_str()));
}

use ergonomics::Access;

struct MoveOnly(u8);

#[derive(Access)]
struct Views {
    #[get]
    exact: Option<String>,
    #[get(option_ref)]
    record: Option<MoveOnly>,
    #[get(option_deref)]
    label: Option<String>,
    #[get(option_deref)]
    bytes: core::option::Option<Vec<u8>>,
    #[get(option_ref)]
    nested: std::option::Option<Option<String>>,
}

#[test]
fn optional_views_borrow_the_original_value_and_storage() {
    let record = Views {
        exact: Some(String::from("exact")),
        record: Some(MoveOnly(7)),
        label: Some(String::from("worker")),
        bytes: Some(vec![1, 2, 3]),
        nested: Some(None),
    };
    let exact: &Option<String> = record.exact();
    let value: Option<&MoveOnly> = record.record();
    let label: Option<&str> = record.label();
    let bytes: Option<&[u8]> = record.bytes();
    let nested: Option<&Option<String>> = record.nested();

    assert!(core::ptr::eq(exact, &record.exact));
    assert!(core::ptr::eq(
        value.unwrap(),
        record.record.as_ref().unwrap()
    ));
    assert_eq!(value.unwrap().0, 7);
    assert_eq!(label, Some("worker"));
    assert_eq!(
        label.unwrap().as_ptr(),
        record.label.as_ref().unwrap().as_ptr()
    );
    assert_eq!(bytes, Some([1, 2, 3].as_slice()));
    assert_eq!(
        bytes.unwrap().as_ptr(),
        record.bytes.as_ref().unwrap().as_ptr()
    );
    assert!(matches!(nested, Some(None)));
    assert!(core::ptr::eq(
        nested.unwrap(),
        record.nested.as_ref().unwrap()
    ));
}

#[test]
fn none_is_preserved_in_each_mode() {
    let record = Views {
        exact: None,
        record: None,
        label: None,
        bytes: None,
        nested: None,
    };
    assert!(record.exact().is_none());
    assert!(record.record().is_none());
    assert!(record.label().is_none());
    assert!(record.bytes().is_none());
    assert!(record.nested().is_none());
}

#[derive(Access)]
struct Qualified {
    #[get(option_ref)]
    core_path: ::core::option::Option<u8>,
    #[get(option_deref)]
    std_path: ::std::option::Option<String>,
    #[get(option_ref)]
    #[allow(unused_parens)]
    parenthesized: (Option<u16>),
}

#[test]
fn standard_paths_and_parenthesized_types_have_the_same_contract() {
    let record = Qualified {
        core_path: Some(4),
        std_path: Some(String::from("qualified")),
        parenthesized: Some(8),
    };
    assert_eq!(record.core_path(), Some(&4));
    assert_eq!(record.std_path(), Some("qualified"));
    assert_eq!(record.parenthesized(), Some(&8));
}

#[derive(Access)]
struct Stored<'a> {
    #[get(option_ref)]
    borrowed: Option<&'a str>,
    #[get(option_deref)]
    viewed: Option<&'a str>,
    #[get(copy)]
    copied: Option<&'a str>,
}

#[test]
fn stored_references_keep_the_outer_borrow_for_optional_views() {
    let record = Stored {
        borrowed: Some("stored"),
        viewed: Some("viewed"),
        copied: Some("copied"),
    };
    let borrow: for<'a> fn(&'a Stored<'static>) -> Option<&'a &'static str> = Stored::borrowed;
    let view: for<'a> fn(&'a Stored<'static>) -> Option<&'a str> = Stored::viewed;
    let copy: fn(&Stored<'static>) -> Option<&'static str> = Stored::copied;
    assert!(core::ptr::eq(
        borrow(&record).unwrap(),
        record.borrowed.as_ref().unwrap()
    ));
    assert_eq!(view(&record), Some("viewed"));
    assert_eq!(copy(&record), Some("copied"));
}

#[derive(Access)]
struct OwnedView {
    #[get(option_deref, name = display_name)]
    #[into(name = take_label)]
    label: Option<String>,
}

#[test]
fn optional_view_and_owned_projection_can_select_the_same_field() {
    let record = OwnedView {
        label: Some(String::from("client")),
    };
    let pointer = record.display_name().unwrap().as_ptr();
    let owned: Option<String> = record.take_label();
    assert_eq!(owned.as_deref(), Some("client"));
    assert_eq!(owned.as_ref().unwrap().as_ptr(), pointer);
}

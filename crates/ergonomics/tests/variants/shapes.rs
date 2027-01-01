use ergonomics::Variants;

#[derive(Debug, PartialEq, Eq, Variants)]
enum Shape {
    #[variant(is, as_ref, try_into)]
    Ready,
    #[variant(is, as_ref, try_into)]
    EmptyTuple(),
    #[variant(is, as_ref, try_into)]
    EmptyNamed {},
    #[variant(is, as_ref, try_into)]
    Value(String),
    #[variant(is, as_ref, try_into)]
    NamedValue { value: String },
    #[variant(is, as_ref, try_into)]
    Pair(String, Vec<u8>),
    #[variant(is, as_ref, try_into)]
    NamedPair { first: String, second: String },
    #[variant(as_ref, try_into)]
    TupleValue((u8, u16)),
}

#[test]
fn zero_field_variants_return_unit_and_check_the_exact_variant() {
    let ready = Shape::Ready;
    assert!(ready.is_ready());
    assert!(!ready.is_empty_tuple());
    assert_eq!(ready.as_ready(), Some(()));
    assert_eq!(ready.as_empty_named(), None);
    assert_eq!(ready.try_into_ready(), Ok(()));

    let tuple = Shape::EmptyTuple();
    assert!(tuple.is_empty_tuple());
    assert_eq!(tuple.as_empty_tuple(), Some(()));
    assert_eq!(tuple.try_into_empty_tuple(), Ok(()));

    let named = Shape::EmptyNamed {};
    assert!(named.is_empty_named());
    assert_eq!(named.as_empty_named(), Some(()));
    assert_eq!(named.try_into_empty_named(), Ok(()));
    assert_eq!(
        Shape::EmptyNamed {}.try_into_ready(),
        Err(Shape::EmptyNamed {})
    );
}

#[test]
fn one_field_variants_return_the_field_without_a_tuple_wrapper() {
    let value = Shape::Value(String::from("tuple"));
    let borrowed: &String = value.as_value().expect("matching tuple variant");
    assert!(value.is_value());
    let Shape::Value(original) = &value else {
        panic!("expected Value");
    };
    assert!(std::ptr::eq(borrowed, original));
    assert_eq!(value.try_into_value(), Ok(String::from("tuple")));

    let value = Shape::NamedValue {
        value: String::from("named"),
    };
    let borrowed: &String = value.as_named_value().expect("matching named variant");
    assert_eq!(borrowed, "named");
    assert!(value.is_named_value());
    assert_eq!(value.try_into_named_value(), Ok(String::from("named")));

    let value = Shape::TupleValue((3, 500));
    let borrowed: &(u8, u16) = value.as_tuple_value().expect("one tuple-valued field");
    assert_eq!(borrowed, &(3, 500));
    assert_eq!(value.try_into_tuple_value(), Ok((3, 500)));
}

#[test]
fn multiple_payload_fields_keep_declaration_order_and_borrow_the_originals() {
    let value = Shape::Pair(String::from("first"), vec![1, 2, 3]);
    let (first, second): (&String, &Vec<u8>) = value.as_pair().expect("pair");
    let Shape::Pair(original_first, original_second) = &value else {
        panic!("expected Pair");
    };
    assert!(std::ptr::eq(first, original_first));
    assert!(std::ptr::eq(second, original_second));
    assert!(value.is_pair());
    assert_eq!(
        value.try_into_pair(),
        Ok((String::from("first"), vec![1, 2, 3]))
    );

    let value = Shape::NamedPair {
        second: String::from("declared second"),
        first: String::from("declared first"),
    };
    let (first, second): (&String, &String) = value.as_named_pair().expect("named pair");
    assert_eq!(
        (first.as_str(), second.as_str()),
        ("declared first", "declared second")
    );
    assert!(value.is_named_pair());
    assert_eq!(
        value.try_into_named_pair(),
        Ok((
            String::from("declared first"),
            String::from("declared second")
        ))
    );
}

#[derive(Variants)]
enum Never {}

#[derive(Variants)]
enum Unselected {
    Data(String),
}

#[derive(Variants)]
enum OnlyUnit {
    #[variant(is, as_ref, try_into)]
    Ready,
}

#[derive(Variants)]
enum OnlyNewtype {
    #[variant(is, as_ref, try_into)]
    Data([u8; 256]),
}

#[derive(Variants)]
enum OnlyNamed {
    #[variant(is, as_ref, try_into)]
    Data { text: String, number: u8 },
}

#[test]
fn single_variant_and_empty_enums_do_not_need_unreachable_fallbacks() {
    let _uninhabited: fn(Never) -> () = |never| match never {};
    let Unselected::Data(data) = Unselected::Data(String::from("ordinary"));
    assert_eq!(data, "ordinary");
    let unit = OnlyUnit::Ready;
    assert!(unit.is_ready());
    assert_eq!(unit.as_ready(), Some(()));
    assert!(unit.try_into_ready().is_ok());
    let newtype = OnlyNewtype::Data([7; 256]);
    assert!(newtype.is_data());
    assert_eq!(newtype.as_data(), Some(&[7; 256]));
    assert_eq!(newtype.try_into_data().ok(), Some([7; 256]));
    let named = OnlyNamed::Data {
        text: String::from("only"),
        number: 2,
    };
    assert!(named.is_data());
    assert_eq!(
        named
            .as_data()
            .map(|(text, number)| (text.as_str(), *number)),
        Some(("only", 2))
    );
    assert_eq!(named.try_into_data().ok(), Some((String::from("only"), 2)));
}

#[repr(u8)]
#[non_exhaustive]
#[derive(Variants)]
enum Status {
    #[variant(is, as_ref, try_into)]
    Ready = 3,
    #[variant(is, as_ref, try_into)]
    Busy = 9,
}

#[test]
fn representation_and_non_exhaustive_attributes_keep_variant_semantics() {
    let status = Status::Ready;
    assert!(status.is_ready());
    assert!(!status.is_busy());
    assert_eq!(status.as_ready(), Some(()));
    assert!(status.try_into_ready().is_ok());
    let Err(status) = Status::Busy.try_into_ready() else {
        panic!("busy must survive mismatch");
    };
    assert!(status.is_busy());
    assert_eq!(status.as_busy(), Some(()));
    assert!(status.try_into_busy().is_ok());
}

use super::*;

#[test]
fn explicit_predicates_replace_inference_and_retain_original_constraints() {
    let implementation = expansion(
        "#[default(bound(T::Item: Default, 'a: 'b))] struct Node<'a, 'b, T: Source> where T::Item: 'a { value: T::Item, next: Option<Box<Self>>, left: &'a str, right: &'b str }",
    );
    assert_eq!(
        predicates(&implementation),
        [
            "T :: Item : 'a",
            "T :: Item : Default",
            "'a : 'b",
            "Self : :: core :: marker :: Sized",
            "T :: Item : :: core :: marker :: Sized",
            "Option < Box < Self > > : :: core :: marker :: Sized",
            "& 'a str : :: core :: marker :: Sized",
            "& 'b str : :: core :: marker :: Sized",
        ]
    );
    assert!(implementation
        .generics
        .params
        .to_token_stream()
        .to_string()
        .contains("T : Source"));
}

#[test]
fn empty_bound_override_retains_owner_and_selected_field_sizing() {
    let implementation = expansion(
        "#[default(bound())] struct Tail<T: ?Sized>(#[default(make())] T) where T: Source;",
    );
    assert_eq!(
        predicates(&implementation),
        [
            "T : Source",
            "Self : :: core :: marker :: Sized",
            "T : :: core :: marker :: Sized",
        ]
    );
    assert!(!predicates(&implementation)
        .iter()
        .any(|predicate| predicate.contains("Default")));
}

#[test]
fn duplicate_exact_predicates_are_not_repeated() {
    let implementation = expansion(
        "struct Pair<T>(T, T) where T: ::core::default::Default, T: ::core::marker::Sized;",
    );
    assert_eq!(
        predicates(&implementation),
        [
            "T : :: core :: default :: Default",
            "T : :: core :: marker :: Sized",
            "Self : :: core :: marker :: Sized",
        ]
    );
}

#[test]
fn higher_ranked_and_associated_predicates_use_normal_rust_syntax() {
    let implementation = expansion(
        "#[default(bound(for<'a> &'a T: Factory, T::Item: Default,))] struct Wrapper<T: Source>(T::Item);",
    );
    assert!(predicates(&implementation).contains(&"for < 'a > & 'a T : Factory".into()));
    assert!(predicates(&implementation).contains(&"T :: Item : Default".into()));
}

use super::*;

#[test]
fn explicit_bounds_replace_inference_but_retain_authored_bounds() {
    let implementation = expansion(
        "#[clone(bound(T::Item: Clone, 'a: 'b))] struct Node<'a, 'b, T: Source> where T::Item: 'a { item: T::Item, next: Option<Box<Self>>, left: &'a (), right: &'b () }",
        OwnershipTrait::Clone,
    );
    assert_eq!(
        predicates(&implementation),
        [
            "T :: Item : 'a",
            "T :: Item : Clone",
            "'a : 'b",
            "Self : :: core :: marker :: Sized",
        ]
    );
    assert!(implementation
        .generics
        .params
        .to_token_stream()
        .to_string()
        .contains("T : Source"));
    assert!(!predicates(&implementation)
        .iter()
        .any(|predicate| predicate.contains("Box")));
}

#[test]
fn empty_bound_overrides_retain_only_original_and_intrinsic_requirements() {
    for selected in [OwnershipTrait::Clone, OwnershipTrait::Copy] {
        let source = format!(
            "#[{}(bound())] struct View<'a, T: ?Sized>(&'a T) where T: 'a;",
            selected.helper()
        );
        let implementation = expansion(&source, selected);
        let requirements = predicates(&implementation);
        assert_eq!(requirements.len(), 2);
        assert_eq!(requirements[0], "T : 'a");
        assert_eq!(
            requirements[1],
            match selected {
                OwnershipTrait::Clone => "Self : :: core :: marker :: Sized",
                OwnershipTrait::Copy => "Self : :: core :: clone :: Clone",
            }
        );
    }
}

#[test]
fn higher_ranked_where_predicates_and_trailing_commas_are_supported() {
    expansion(
        "#[clone(bound(for<'a> &'a T: IntoIterator, T: Clone,))] struct Items<T>(T);",
        OwnershipTrait::Clone,
    );
    expansion(
        "#[copy(bound(T: Copy,),)] struct Item<T>(T);",
        OwnershipTrait::Copy,
    );
}

#[test]
fn repeated_field_and_existing_where_predicates_are_not_duplicated() {
    let implementation = expansion(
        "struct Pair<T> where T: ::core::clone::Clone { left: T, right: T }",
        OwnershipTrait::Clone,
    );
    assert_eq!(
        predicates(&implementation),
        [
            "T : :: core :: clone :: Clone",
            "Self : :: core :: marker :: Sized",
        ]
    );
}

#[test]
fn explicit_enum_borrows_and_fresh_names_preserve_declared_identifiers() {
    let implementation = expansion(
        "enum Event<const __ergonomics_clone_field0: usize> { Item { __ergonomics_clone_field1: [u8; __ergonomics_clone_field0] }, r#type(r#type) }",
        OwnershipTrait::Clone,
    );
    let output = implementation.to_token_stream().to_string();
    assert!(output
        .contains("& Self :: Item { __ergonomics_clone_field1 : ref __ergonomics_clone_field2"));
    assert!(output.contains("& Self :: r#type (ref __ergonomics_clone_field3"));
    assert!(output.contains("< [u8 ; __ergonomics_clone_field0] as :: core :: clone :: Clone > :: clone (__ergonomics_clone_field2)"));
}

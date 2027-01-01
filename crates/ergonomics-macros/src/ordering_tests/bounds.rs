use super::*;

#[test]
fn overrides_replace_inference_and_keep_original_and_intrinsic_requirements() {
    for selected in TRAITS {
        let source = format!(
            "#[{}(bound(T::Item: Selected, 'a: 'b))] struct Key<'a, 'b, T: Source> where T::Item: 'a {{ item: T::Item, left: &'a (), right: &'b () }}",
            selected.helper()
        );
        let file = expansion(&source, selected);
        let expected = vec![
            "T :: Item : 'a".to_string(),
            "T :: Item : Selected".to_string(),
            "'a : 'b".to_string(),
            selected.intrinsic().to_token_stream().to_string(),
        ];
        assert_eq!(predicates(&file), expected);
        assert!(implementation(&file)
            .generics
            .params
            .to_token_stream()
            .to_string()
            .contains("T : Source"));
        assert!(body(&file).contains(&format!(
            "< T :: Item as :: core :: cmp :: {} >",
            selected.name()
        )));
    }
}

#[test]
fn empty_overrides_do_not_remove_required_field_operations_or_supertraits() {
    for selected in TRAITS {
        let file = expansion(
            &format!(
                "#[{}(bound())] struct Key<T: ?Sized>(T) where T: Existing;",
                selected.helper()
            ),
            selected,
        );
        assert_eq!(
            predicates(&file),
            [
                "T : Existing".to_string(),
                selected.intrinsic().to_token_stream().to_string(),
            ]
        );
        assert!(body(&file).contains(&format!("< T as :: core :: cmp :: {} >", selected.name())));
        assert!(!predicates(&file)
            .iter()
            .any(|predicate| predicate.contains("Sized")));
    }
}

#[test]
fn recursive_fields_retain_the_actual_owner_self() {
    for selected in TRAITS {
        let file = expansion(
            &format!(
                "#[{}(bound(T: Selected))] struct Node<T> {{ item: T, next: Option<Box<Self>> }}",
                selected.helper()
            ),
            selected,
        );
        assert_eq!(
            implementation(&file).self_ty.to_token_stream().to_string(),
            "Node < T >"
        );
        assert!(body(&file).contains(&format!(
            "< Option < Box < Self > > as :: core :: cmp :: {} >",
            selected.name()
        )));
    }
}

#[test]
fn higher_ranked_predicates_lifetimes_and_defaults_are_preserved() {
    for selected in TRAITS {
        let file = expansion(&format!(
            "#[{}(bound(for<'a> &'a T: IntoIterator, T: Selected,),)] struct Key<T = u8, const N: usize = 3>([T; N]);",
            selected.helper()
        ), selected);
        assert!(predicates(&file)
            .iter()
            .any(|predicate| predicate == "for < 'a > & 'a T : IntoIterator"));
        for parameter in &implementation(&file).generics.params {
            match parameter {
                GenericParam::Type(parameter) => assert!(parameter.default.is_none()),
                GenericParam::Const(parameter) => assert!(parameter.default.is_none()),
                GenericParam::Lifetime(_) => {}
            }
        }
        assert_eq!(
            implementation(&file).self_ty.to_token_stream().to_string(),
            "Key < T , N >"
        );
    }
}

#[test]
fn repeated_field_predicates_and_original_identical_requirements_are_deduplicated() {
    for selected in TRAITS {
        let path = selected.path().to_token_stream().to_string();
        let file = expansion(
            &format!("struct Pair<T> where T: {path} {{ first: T, second: T }}"),
            selected,
        );
        assert_eq!(
            predicates(&file)
                .iter()
                .filter(|predicate| **predicate == format!("T : {path}"))
                .count(),
            1
        );
    }
}

#[test]
fn helpers_remain_independent_and_ignore_other_derives_configuration() {
    let source = "#[partial_eq(bound(T: Equal))] #[eq(bound(T: TotalEqual))] #[hash(bound(T: Digest))] #[partial_ord(bound(T: Compare))] #[ord(bound(T: Total))] struct Key<T>(T);";
    let partial = expansion(source, OrderingTrait::PartialOrd);
    assert_eq!(
        predicates(&partial),
        ["T : Compare", "Self : :: core :: cmp :: PartialEq"]
    );
    let total = expansion(source, OrderingTrait::Ord);
    assert_eq!(
        predicates(&total),
        [
            "T : Total",
            "Self : :: core :: cmp :: Eq + :: core :: cmp :: PartialOrd"
        ]
    );
}

#[test]
fn generated_names_avoid_generic_field_and_discriminant_identifiers() {
    let source = "#[repr(i16)] enum Key<const __ergonomics_other0: usize, const __ergonomics_ordering0: usize> { Value { __ergonomics_left_field0: [u8; __ergonomics_other0], __ergonomics_right_field0: [u8; __ergonomics_ordering0] } = __ergonomics_discriminant_base0, Empty = 0 }";
    for selected in TRAITS {
        let file = expansion(source, selected);
        let expanded = file.to_token_stream().to_string();
        assert!(expanded.contains("__ergonomics_other1 : & Self"));
        assert!(expanded.contains("__ergonomics_left_field0 : ref __ergonomics_left_field1"));
        assert!(expanded.contains("__ergonomics_right_field0 : ref __ergonomics_right_field2"));
        assert!(expanded.contains("__ergonomics_ordering1 => return __ergonomics_ordering1"));
        assert!(expanded.contains("let [__ergonomics_discriminant_base1]"));
        assert!(!expanded.contains("let [__ergonomics_discriminant_base0]"));
    }
}

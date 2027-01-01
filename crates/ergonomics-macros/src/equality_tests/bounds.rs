use super::*;

#[test]
fn eq_keeps_its_intrinsic_partial_eq_requirement_and_checks_every_field() {
    let file = expansion(
        "enum Key<T> { Unit, Value(T), Pair(u8, PhantomData<T>) }",
        EqualityTrait::Eq,
    );
    let public = implementation(&file);
    assert!(public.items.is_empty());
    assert_eq!(
        predicates(public),
        [
            "T : :: core :: cmp :: Eq",
            "u8 : :: core :: cmp :: Eq",
            "PhantomData < T > : :: core :: cmp :: Eq",
            "Self : :: core :: cmp :: PartialEq",
        ]
    );
    let proof = proof_impl(&file);
    assert_eq!(proof.generics, public.generics);
    assert_eq!(proof.self_ty, public.self_ty);
    let body = method(proof).block.to_token_stream().to_string();
    for ty in ["T", "u8", "PhantomData < T >"] {
        assert!(body.contains(&format!("__ergonomics_require_eq0 :: < {ty} > ()")));
    }
    assert!(body.contains("? :: core :: marker :: Sized + :: core :: cmp :: Eq"));
    assert!(!file.to_token_stream().to_string().contains("allow"));
    assert!(!file
        .to_token_stream()
        .to_string()
        .contains("assert_receiver_is_total_eq"));
}

#[test]
fn empty_eq_overrides_cannot_remove_the_field_proof() {
    let file = expansion("#[eq(bound())] struct Key(f64);", EqualityTrait::Eq);
    let public = implementation(&file);
    assert_eq!(predicates(public), ["Self : :: core :: cmp :: PartialEq"]);
    let proof = proof_impl(&file);
    assert_eq!(proof.generics, public.generics);
    let body = method(proof).block.to_token_stream().to_string();
    assert!(body.contains("__ergonomics_require_eq0 :: < f64 > ()"));
}

#[test]
fn recursive_eq_proof_retains_actual_owner_self_and_explicit_bounds() {
    let file = expansion(
        "#[eq(bound(T::Item: Eq))] struct Node<T> where T: Source { value: T::Item, next: Option<Box<Self>> }",
        EqualityTrait::Eq,
    );
    let public = implementation(&file);
    assert_eq!(
        predicates(public),
        [
            "T : Source",
            "T :: Item : Eq",
            "Self : :: core :: cmp :: PartialEq",
        ]
    );
    let proof = proof_impl(&file);
    assert_eq!(proof.generics, public.generics);
    assert_eq!(proof.self_ty.to_token_stream().to_string(), "Node < T >");
    assert!(method(proof)
        .block
        .to_token_stream()
        .to_string()
        .contains("__ergonomics_require_eq0 :: < Option < Box < Self > > > ()"));
}

#[test]
fn explicit_bounds_replace_inference_and_preserve_authored_predicates() {
    for selected in TRAITS {
        let helper = selected.helper();
        let source = format!(
            "#[{helper}(bound(T::Item: Selected, 'a: 'b))] struct Key<'a, 'b, T: Source> where T::Item: 'a {{ value: T::Item, left: &'a (), right: &'b () }}"
        );
        let file = expansion(&source, selected);
        let public = implementation(&file);
        let mut expected = vec!["T :: Item : 'a", "T :: Item : Selected", "'a : 'b"];
        if matches!(selected, EqualityTrait::Eq) {
            expected.push("Self : :: core :: cmp :: PartialEq");
        }
        assert_eq!(predicates(public), expected);
        assert!(public
            .generics
            .params
            .to_token_stream()
            .to_string()
            .contains("T : Source"));
    }
}

#[test]
fn empty_overrides_preserve_original_and_intrinsic_requirements() {
    for selected in TRAITS {
        let source = format!(
            "#[{}(bound())] struct Key<T: ?Sized>(T) where T: Existing;",
            selected.helper()
        );
        let file = expansion(&source, selected);
        let requirements = predicates(implementation(&file));
        let mut expected = vec!["T : Existing"];
        if matches!(selected, EqualityTrait::Eq) {
            expected.push("Self : :: core :: cmp :: PartialEq");
        }
        assert_eq!(requirements, expected);
    }
}

#[test]
fn normal_where_predicates_and_generic_defaults_are_preserved() {
    for selected in TRAITS {
        let source = format!(
            "#[{}(bound(for<'a> &'a T: IntoIterator, T: Selected,),)] struct Key<T = u8, const N: usize = 3>([T; N]);",
            selected.helper()
        );
        let file = expansion(&source, selected);
        let public = implementation(&file);
        assert!(predicates(public)
            .iter()
            .any(|predicate| predicate == "for < 'a > & 'a T : IntoIterator"));
        for parameter in &public.generics.params {
            match parameter {
                GenericParam::Type(parameter) => assert!(parameter.default.is_none()),
                GenericParam::Const(parameter) => assert!(parameter.default.is_none()),
                GenericParam::Lifetime(_) => {}
            }
        }
        assert_eq!(
            public.self_ty.to_token_stream().to_string(),
            "Key < T , N >"
        );
    }
}

#[test]
fn repeated_fields_and_existing_predicates_are_not_duplicated() {
    for selected in TRAITS {
        let path = selected.path().to_token_stream().to_string();
        let source = format!("struct Pair<T> where T: {path} {{ left: T, right: T }}");
        let file = expansion(&source, selected);
        assert_eq!(
            predicates(implementation(&file))
                .iter()
                .filter(|predicate| **predicate == format!("T : {path}"))
                .count(),
            1
        );
    }
}

#[test]
fn fresh_names_avoid_generic_and_field_identifiers() {
    let source = "enum Key<const __ergonomics_other0: usize, const __ErgonomicsHasher0: usize, const __ErgonomicsFieldsEq0: usize> { Item { __ergonomics_left_field0: [u8; __ergonomics_other0], __ergonomics_right_field0: [u8; __ErgonomicsHasher0], __ergonomics_hash_field0: [u8; __ErgonomicsFieldsEq0] } }";
    let partial = expansion(source, EqualityTrait::PartialEq)
        .to_token_stream()
        .to_string();
    assert!(partial.contains("__ergonomics_other1 : & Self"));
    assert!(partial.contains("__ergonomics_left_field0 : ref __ergonomics_left_field1"));
    assert!(partial.contains("__ergonomics_right_field0 : ref __ergonomics_right_field2"));
    let hash = expansion(source, EqualityTrait::Hash)
        .to_token_stream()
        .to_string();
    assert!(hash.contains("__ErgonomicsHasher1 : :: core :: hash :: Hasher"));
    assert!(hash.contains("__ergonomics_hash_field0 : ref __ergonomics_hash_field3"));
    let eq = expansion(source, EqualityTrait::Eq)
        .to_token_stream()
        .to_string();
    assert!(eq.contains("trait __ErgonomicsFieldsEq1"));
}

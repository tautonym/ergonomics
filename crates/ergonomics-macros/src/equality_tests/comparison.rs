use super::*;

#[test]
fn only_nonempty_eq_predicates_add_liveness_beside_the_existing_field_proof() {
    for selected in TRAITS {
        let helper = selected.helper();
        for (attribute, authored) in [
            (String::new(), false),
            (format!("#[{helper}(bound())]"), false),
            (format!("#[{helper}(bound(T: Policy))]"), true),
        ] {
            let file = expansion(&format!("{attribute} struct Owner<T>(T);"), selected);
            let is_eq = matches!(selected, EqualityTrait::Eq);
            assert_eq!(
                file.items.len(),
                1 + usize::from(is_eq) + usize::from(is_eq && authored),
            );
            let standard = implementation(&file);
            assert_eq!(standard.attrs, [parse_quote!(#[automatically_derived])]);
            if is_eq {
                let field_proof = proof_impl(&file);
                assert_eq!(field_proof.generics, standard.generics);
                assert_eq!(field_proof.self_ty, standard.self_ty);
                assert!(!field_proof.items.is_empty());
            }
        }
    }
}

#[test]
fn ordinary_struct_and_enum_shapes_emit_parseable_standard_trait_impls() {
    for source in [
        "struct Unit;",
        "struct EmptyTuple();",
        "struct EmptyNamed {}",
        "pub struct Record<T> { first: T, count: u8 }",
        "struct Tuple<'a, T: ?Sized, const N: usize>(&'a T, [u8; N]);",
        "struct Tail<T: ?Sized>(T);",
        "enum Empty {}",
        "enum One<T> { Item(T) }",
        "enum Event<T> { Unit, Tuple(T), Named { item: T, count: u8 }, EmptyTuple(), EmptyNamed {} }",
        "#[repr(u8)] enum Code { Last = 9, First = 2 }",
        "enum Raw { r#type { r#match: u8 }, r#loop(u8) }",
    ] {
        for selected in TRAITS {
            let file = expansion(source, selected);
            let implementation = implementation(&file);
            assert_eq!(implementation.trait_.as_ref().unwrap().1, selected.path());
            assert!(implementation
                .attrs
                .iter()
                .any(|attribute| attribute.path().is_ident("automatically_derived")));
        }
    }
}

#[test]
fn inferred_bounds_name_complete_field_types_not_contained_parameters() {
    let source = "struct Key<'a, T: ?Sized, S: Source, const N: usize> { shared: Arc<T>, view: &'a T, item: S::Item, marker: PhantomData<S>, bytes: [u8; N] }";
    for selected in TRAITS {
        let file = expansion(source, selected);
        let requirements = predicates(implementation(&file));
        let path = selected.path().to_token_stream().to_string();
        let mut expected = [
            "Arc < T >",
            "& 'a T",
            "S :: Item",
            "PhantomData < S >",
            "[u8 ; N]",
        ]
        .map(|ty| format!("{ty} : {path}"))
        .to_vec();
        if matches!(selected, EqualityTrait::Eq) {
            expected.push("Self : :: core :: cmp :: PartialEq".into());
        }
        assert_eq!(requirements, expected);
    }
}

#[test]
fn partial_eq_calls_the_exact_field_trait_in_short_circuit_order() {
    let file = expansion(
        "struct Key { first: A, second: B, third: C }",
        EqualityTrait::PartialEq,
    );
    let implementation = implementation(&file);
    let method = method(implementation);
    assert_eq!(method.sig.ident, "eq");
    assert!(method.sig.generics.params.is_empty());
    assert_eq!(
        method.sig.output.to_token_stream().to_string(),
        "-> :: core :: primitive :: bool"
    );
    let body = method.block.to_token_stream().to_string();
    for (field, ty) in [("first", "A"), ("second", "B"), ("third", "C")] {
        assert_eq!(
            body.matches(&format!(
                "< {ty} as :: core :: cmp :: PartialEq > :: eq (& self . {field} , & __ergonomics_other0 . {field})"
            ))
            .count(),
            1
        );
    }
    assert_eq!(body.matches("&&").count(), 2);
    assert!(body.find("self . first").unwrap() < body.find("self . second").unwrap());
    assert!(body.find("self . second").unwrap() < body.find("self . third").unwrap());
    assert!(!body.contains(":: ne"));
}

#[test]
fn enum_equality_matches_borrowed_variant_pairs_before_fields() {
    let file = expansion(
        "enum Event<T> { Empty, Item(T), Named { value: T, code: u8 } }",
        EqualityTrait::PartialEq,
    );
    let body = method(implementation(&file))
        .block
        .to_token_stream()
        .to_string();
    assert!(body.contains("match (self , __ergonomics_other0)"));
    assert!(body.contains("(& Self :: Empty , & Self :: Empty) => true"));
    assert!(body.contains("& Self :: Item (ref __ergonomics_left_field0"));
    assert!(body.contains("& Self :: Item (ref __ergonomics_right_field0"));
    assert!(body.contains("& Self :: Named { value : ref __ergonomics_left_field1"));
    assert_eq!(body.matches(":: eq").count(), 3);
    assert!(body.contains("_ => false"));
    assert!(!body.contains("discriminant"));
}

#[test]
fn single_variant_equality_has_no_unreachable_mismatch_arm() {
    for source in [
        "enum Only { Value }",
        "enum Only<T> { Value(T) }",
        "enum Only<T> { Value { value: T } }",
    ] {
        let file = expansion(source, EqualityTrait::PartialEq);
        let body = method(implementation(&file))
            .block
            .to_token_stream()
            .to_string();
        assert!(!body.contains("_ =>"));
    }
}

#[test]
fn empty_forms_do_not_invent_field_operations() {
    for source in ["struct Unit;", "struct Empty();", "struct Empty {}"] {
        let partial = expansion(source, EqualityTrait::PartialEq);
        assert_eq!(
            method(implementation(&partial))
                .block
                .to_token_stream()
                .to_string(),
            "{ true }"
        );
        let hash = expansion(source, EqualityTrait::Hash);
        assert!(method(implementation(&hash)).block.stmts.is_empty());
        let eq = expansion(source, EqualityTrait::Eq);
        assert!(implementation(&eq).items.is_empty());
        assert_eq!(eq.items.len(), 1);
    }
    for selected in [EqualityTrait::PartialEq, EqualityTrait::Hash] {
        let file = expansion("enum Empty {}", selected);
        let body = method(implementation(&file))
            .block
            .to_token_stream()
            .to_string();
        assert_eq!(body, "{ match * self { } }");
        assert!(!body.contains("unreachable"));
    }
    let eq = expansion("enum Empty {}", EqualityTrait::Eq);
    assert_eq!(eq.items.len(), 1);
}

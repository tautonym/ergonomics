use super::*;

#[test]
fn all_struct_and_enum_shapes_emit_one_standard_trait_method() {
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
        "#[repr(i16)] enum State<T> { Last(T) = 99, Empty = -5, Next { value: T } }",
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
            let method = method(&file);
            assert_eq!(method.sig.ident, selected.method());
            assert_eq!(
                method.sig.output.to_token_stream().to_string(),
                format!("-> {}", selected.output())
            );
            assert!(method.sig.generics.params.is_empty());
        }
    }
}

#[test]
fn inferred_predicates_name_complete_field_types_not_their_parameters() {
    let source = "struct Key<'a, T: ?Sized, S: Source, const N: usize> { shared: Arc<T>, view: &'a T, item: S::Item, marker: PhantomData<S>, bytes: [u8; N] }";
    for selected in TRAITS {
        let file = expansion(source, selected);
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
        expected.push(selected.intrinsic().to_token_stream().to_string());
        assert_eq!(predicates(&file), expected);
    }
}

#[test]
fn exact_field_trait_calls_are_once_each_and_in_declaration_order() {
    for selected in TRAITS {
        let file = expansion("struct Key { first: A, second: B, third: C }", selected);
        let body = body(&file);
        let trait_name = selected.name();
        let method = selected.method();
        for (field, ty) in [("first", "A"), ("second", "B"), ("third", "C")] {
            assert_eq!(
                body.matches(&format!(
                    "< {ty} as :: core :: cmp :: {trait_name} > :: {method} (& self . {field} , & __ergonomics_other0 . {field})"
                ))
                .count(),
                1
            );
        }
        assert!(body.find("self . first").unwrap() < body.find("self . second").unwrap());
        assert!(body.find("self . second").unwrap() < body.find("self . third").unwrap());
        assert_eq!(body.matches("return").count(), 2);
        assert!(!body.contains("unwrap"));
        assert!(!body.contains("unsafe"));
        assert!(!body.contains("clone"));
    }
}

#[test]
fn partial_sequence_continues_only_on_some_equal() {
    let file = expansion("struct Key(A, B, C);", OrderingTrait::PartialOrd);
    let body = body(&file);
    assert_eq!(
        body.matches(
            ":: core :: option :: Option :: Some (:: core :: cmp :: Ordering :: Equal) => { }"
        )
        .count(),
        2
    );
    assert!(body.contains("__ergonomics_ordering0 => return __ergonomics_ordering0"));
    assert!(body.contains("__ergonomics_ordering1 => return __ergonomics_ordering1"));
    assert!(!body.contains("is_none"));
    assert!(!body.contains("unwrap_or"));
    assert!(!body.contains(":: lt"));
}

#[test]
fn empty_shapes_return_equal_and_empty_enums_match_the_referent() {
    for selected in TRAITS {
        for source in ["struct Unit;", "struct Empty();", "struct Empty {}"] {
            let file = expansion(source, selected);
            let equal = selected.wrap(quote!(::core::cmp::Ordering::Equal));
            assert_eq!(body(&file), quote!({ #equal }).to_string());
        }
        let file = expansion("enum Empty {}", selected);
        assert_eq!(body(&file), "{ match * self { } }");
    }
}

#[test]
fn enum_pairs_borrow_payloads_and_distinct_variants_only_compare_tags() {
    for selected in TRAITS {
        let file = expansion(
            "enum Event<T> { Empty, Item(T), Named { value: T, code: u8 } }",
            selected,
        );
        let body = body(&file);
        assert!(body.contains("match (self , __ergonomics_other0)"));
        assert!(body.contains("& Self :: Item (ref __ergonomics_left_field0"));
        assert!(body.contains("& Self :: Item (ref __ergonomics_right_field0"));
        assert!(body.contains("& Self :: Named { value : ref __ergonomics_left_field1"));
        assert!(body.contains("_ => { let __ergonomics_left_discriminant0"));
        assert_eq!(body.matches("& Self :: Item (..)").count(), 2);
        assert_eq!(body.matches("& Self :: Named { .. }").count(), 2);
        assert_eq!(body.matches("< T as :: core :: cmp ::").count(), 2);
        assert_eq!(
            body.matches("< :: core :: primitive :: isize as :: core :: cmp :: Ord > :: cmp")
                .count(),
            1
        );
    }
}

#[test]
fn single_variant_enums_have_no_unreachable_fallback_or_tag_work() {
    for selected in TRAITS {
        for source in [
            "enum Only { Value }",
            "enum Only<T> { Value(T) }",
            "enum Only<T> { Value { value: T } }",
        ] {
            let file = expansion(source, selected);
            let body = body(&file);
            assert!(!body.contains("_ =>"));
            assert!(!body.contains("discriminant"));
            assert!(!body.contains("const {"));
        }
    }
}

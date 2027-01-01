use super::*;

#[test]
fn all_constructible_struct_and_selected_enum_shapes_emit_the_standard_trait() {
    for source in [
        "struct Unit;",
        "struct EmptyTuple();",
        "struct EmptyNamed {}",
        "struct Record<T> { value: T, flag: bool }",
        "struct Tuple<'a, const N: usize>(&'a str, [u8; N]);",
        "enum Choice<T> { #[default] Empty, Data(T) }",
        "enum Choice<T> { Empty, #[default] Data(T) }",
        "enum Choice<T> { Empty, #[default] Data { value: T } }",
        "enum Choice { #[default] EmptyTuple() }",
        "enum Choice { #[default] EmptyNamed {} }",
        "#[repr(u8)] enum Code { Later = 9, #[default] Earlier = 2 }",
        "#[non_exhaustive] enum Mode { #[default] #[non_exhaustive] Selected { value: u8 }, Other }",
    ] {
        let implementation = expansion(source);
        assert_eq!(
            implementation.trait_.as_ref().unwrap().1,
            parse_quote!(::core::default::Default)
        );
        assert!(!implementation
            .attrs
            .iter()
            .any(|attribute| attribute.path().is_ident("automatically_derived")));
        let method = method(&implementation);
        assert_eq!(method.sig.ident, "default");
        assert!(method.sig.inputs.is_empty());
        assert!(method.sig.generics.params.is_empty());
        assert_eq!(method.sig.output, parse_quote!(-> Self));
    }
}

#[test]
fn inferred_bounds_use_complete_field_types_and_actual_sizing_requirements() {
    let implementation = expansion(
        "struct Options<T, S: Source, const N: usize> { items: Vec<T>, marker: PhantomData<T>, value: S::Item, bytes: [u8; N] }",
    );
    assert_eq!(
        predicates(&implementation),
        [
            "Vec < T > : :: core :: default :: Default",
            "PhantomData < T > : :: core :: default :: Default",
            "S :: Item : :: core :: default :: Default",
            "[u8 ; N] : :: core :: default :: Default",
            "Self : :: core :: marker :: Sized",
            "Vec < T > : :: core :: marker :: Sized",
            "PhantomData < T > : :: core :: marker :: Sized",
            "S :: Item : :: core :: marker :: Sized",
            "[u8 ; N] : :: core :: marker :: Sized",
        ]
    );
}

#[test]
fn explicit_initializers_do_not_infer_default_for_their_field_types() {
    let implementation = expansion(
        "struct Options<T> { #[default(make::<T>())] value: T, missing: Option<T>, #[default(7)] retries: u8 }",
    );
    assert_eq!(
        predicates(&implementation),
        [
            "Option < T > : :: core :: default :: Default",
            "Self : :: core :: marker :: Sized",
            "T : :: core :: marker :: Sized",
            "Option < T > : :: core :: marker :: Sized",
            "u8 : :: core :: marker :: Sized",
        ]
    );
    let body = body(&implementation);
    assert!(body.contains("value : make :: < T > ()"));
    assert!(
        body.contains("missing : < Option < T > as :: core :: default :: Default > :: default ()")
    );
    assert!(body.contains("retries : 7"));
    assert!(!body.contains("Into"));
}

#[test]
fn unselected_enum_payloads_add_no_bounds_or_initializers() {
    let implementation = expansion(
        "enum Policy<T, S> { Hidden(T), #[default] Selected { value: S, #[default(3)] retries: u8 }, Other { payload: T } }",
    );
    assert_eq!(
        predicates(&implementation),
        [
            "S : :: core :: default :: Default",
            "Self : :: core :: marker :: Sized",
            "S : :: core :: marker :: Sized",
            "u8 : :: core :: marker :: Sized",
        ]
    );
    let body = body(&implementation);
    assert!(body.contains("Self :: Selected"));
    assert!(!body.contains("Hidden"));
    assert!(!body.contains("Other"));
}

#[test]
fn a_unit_default_variant_does_not_require_payload_traits() {
    let implementation = expansion("enum State<T> { Some(T), #[default] None }");
    assert_eq!(
        predicates(&implementation),
        ["Self : :: core :: marker :: Sized"]
    );
    assert_eq!(body(&implementation), "{ Self :: None }");
}

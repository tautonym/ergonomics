use super::*;

#[test]
fn only_complete_shown_field_types_need_debug() {
    let implementation = expansion(
        "struct Handle<T> { shown: core::marker::PhantomData<fn() -> T>, #[debug(redact)] secret: T }",
    );
    assert_eq!(
        predicates(&implementation),
        ["core :: marker :: PhantomData < fn () -> T > : :: core :: fmt :: Debug"]
    );
    let implementation = expansion("enum Event<T> { Value(#[debug(redact)] T), Flag(bool) }");
    assert_eq!(
        predicates(&implementation),
        ["bool : :: core :: fmt :: Debug"]
    );
}

#[test]
fn explicit_empty_bounds_keep_original_constraints() {
    let implementation = expansion(
        "#[debug(bound())] struct Secret<T: ?Sized> where T: Policy { #[debug(redact)] value: T }",
    );
    assert_eq!(predicates(&implementation), ["T : Policy"]);
    assert!(implementation
        .generics
        .to_token_stream()
        .to_string()
        .contains("T : ? Sized"));
}

#[test]
fn bound_overrides_replace_inference_without_rewriting_owner_scope() {
    let implementation = expansion(
        "#[debug(explicit, bound(T: core::fmt::Debug, Self: Policy))] struct Node<T> { #[debug(show)] value: T, #[debug(show)] next: Option<Box<Self>> }",
    );
    assert_eq!(
        predicates(&implementation),
        ["T : core :: fmt :: Debug", "Self : Policy"]
    );
    assert!(body(&implementation).contains("self . next"));
}

#[test]
fn declaration_bounds_are_deduplicated_but_never_removed() {
    let implementation =
        expansion("struct Pair<T> where T: ::core::fmt::Debug, T: Policy { first: T, second: T }");
    assert_eq!(
        predicates(&implementation),
        ["T : :: core :: fmt :: Debug", "T : Policy"]
    );
}

#[test]
fn lifetimes_const_generics_and_unsized_fields_keep_their_shapes() {
    let implementation = expansion(
        "struct Packet<'a, T: ?Sized, const N: usize> { header: &'a [u8; N], #[debug(redact)] body: T }",
    );
    assert_eq!(
        predicates(&implementation),
        ["& 'a [u8 ; N] : :: core :: fmt :: Debug"]
    );
    assert_eq!(implementation.generics.params.len(), 3);
    let implementation = expansion("struct Slice<T: ?Sized>(T);");
    assert_eq!(predicates(&implementation), ["T : :: core :: fmt :: Debug"]);
    assert!(body(&implementation).contains("& & self . 0"));
}

#[test]
fn authored_nonempty_bounds_use_only_the_existing_targeted_liveness_helper() {
    let output =
        expand(syn::parse_str("#[debug(bound(T: Capability))] struct Handle<T>(T);").unwrap())
            .unwrap()
            .to_string();
    assert_eq!(output.matches("allow (dead_code)").count(), 1);
    assert!(output.contains("trait __ErgonomicsExplicitBounds"));
    for declaration in [
        "struct Handle<T>(T);",
        "#[debug(bound())] struct Handle<T>(T);",
    ] {
        let output = expand(syn::parse_str(declaration).unwrap())
            .unwrap()
            .to_string();
        assert!(!output.contains("allow"));
        assert!(!output.contains("__ErgonomicsExplicitBounds"));
    }
}

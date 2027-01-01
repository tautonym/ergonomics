use super::*;

#[test]
fn field_initializers_remain_in_the_owner_scope_without_a_closure() {
    let implementation = expansion(
        "struct Options { #[default(Self::BASE + 1)] count: usize, #[default(make!(Self))] state: State, #[default({ struct Local; impl Local { fn new() -> Self { Self } } Local::new() })] local: Local }",
    );
    let body = body(&implementation);
    assert!(body.contains("Self :: BASE + 1"));
    assert_eq!(body.matches("make ! (Self)").count(), 1);
    assert!(body.contains("fn new () -> Self { Self }"));
    assert!(!body.contains("||"));
    assert!(!body.contains("__ergonomics"));
    assert!(!implementation
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("automatically_derived")));
}

#[test]
fn initializers_are_emitted_once_in_declaration_order() {
    let implementation =
        expansion("struct Trace { #[default(first())] a: A, b: B, #[default(third())] c: C }");
    let body = body(&implementation);
    assert_eq!(body.matches("first ()").count(), 1);
    assert_eq!(
        body.matches("< B as :: core :: default :: Default > :: default ()")
            .count(),
        1
    );
    assert_eq!(body.matches("third ()").count(), 1);
    assert!(body.find("first ()").unwrap() < body.find("< B as").unwrap());
    assert!(body.find("< B as").unwrap() < body.find("third ()").unwrap());
}

#[test]
fn ordinary_control_flow_is_not_rewritten_or_hidden_in_another_function() {
    let implementation = expansion(
        "struct Flow { #[default({ if stop() { return Self { value: 4 }; } next()? })] value: u8 }",
    );
    let body = body(&implementation);
    assert!(body.contains("return Self { value : 4 }"));
    assert!(body.contains("next () ?"));
    assert!(!body.contains("||"));
}

#[test]
fn expressions_support_tuples_commas_generics_and_blocks() {
    for source in [
        "struct Value(#[default(3,)] u8);",
        "struct Value(#[default((1, 2))] (u8, u8));",
        "struct Value(#[default(make::<A, B>())] Pair<A, B>);",
        "struct Value(#[default({ let first = 1; first + 2 },)] u8);",
        "struct Value(#[default(|| 2)] fn() -> u8);",
    ] {
        expansion(source);
    }
}

#[test]
fn raw_identifiers_and_shadowed_standard_names_need_no_generated_bindings() {
    let implementation = expansion(
        "struct r#type<Default, Sized, SelfLike> { r#match: Default, r#loop: Sized, #[default(make::<SelfLike>())] other: SelfLike }",
    );
    let body = body(&implementation);
    assert!(body.contains("r#match : < Default as :: core :: default :: Default > :: default ()"));
    assert!(body.contains("r#loop : < Sized as :: core :: default :: Default > :: default ()"));
    assert!(!body.contains("let "));
}

#[test]
fn unrelated_attributes_and_builder_defaults_do_not_choose_trait_initializers() {
    let implementation = expansion(
        "#[builder] struct Options { #[builder(default = 9)] count: u8, #[get(copy)] flag: bool }",
    );
    let body = body(&implementation);
    assert!(body.contains("< u8 as :: core :: default :: Default > :: default ()"));
    assert!(body.contains("< bool as :: core :: default :: Default > :: default ()"));
    assert!(!body.contains('9'));
}

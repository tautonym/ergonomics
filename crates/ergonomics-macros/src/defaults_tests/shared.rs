use super::*;

#[test]
fn shared_expressions_have_typed_closure_context_and_scoped_evaluators() {
    let value = expansion(
        "#[default(builder)] struct Options { #[builder(default = 3)] count: u8, #[builder(default = source())] result: Result<u8, E> }",
    );
    let body = body(&value);
    assert_eq!(body.matches("fn __ergonomics_default_value <").count(), 2);
    assert!(body.contains("impl :: core :: ops :: FnOnce () -> __ErgonomicsDefaultValue"));
    assert!(body.contains("__ergonomics_default_value :: < u8 > (| | 3)"));
    assert!(body.contains("__ergonomics_default_value :: < Result < u8 , E > > (| | source ())"));
    assert!(!body.contains(":: default ()"));
}

#[test]
fn trait_only_and_unselected_policies_need_no_evaluation_helper() {
    let value = expansion(
        "#[default(builder)] struct Options<T> { #[builder(default)] value: T, optional: Option<T> }",
    );
    assert!(!body(&value).contains("FnOnce"));
    assert!(!body(&value).contains("Option :: None"));
    assert!(predicates(&value).contains(&"T : :: core :: default :: Default".to_owned()));
    assert!(predicates(&value).contains(&"Option < T > : :: core :: default :: Default".to_owned()));
}

#[test]
fn required_and_implicit_option_fields_keep_ordinary_default_initializers() {
    let value = expansion(
        "#[default(builder)] struct Options { #[builder(required)] #[default(Some(5))] required: Option<u8>, #[default(Some(7))] optional: Option<u8> }",
    );
    let body = body(&value);
    assert!(body.contains("required : Some (5)"));
    assert!(body.contains("optional : Some (7)"));
    assert!(!body.contains("FnOnce"));
}

#[test]
fn explicit_bound_overrides_keep_their_original_scope() {
    let value = expansion(
        "#[default(bound(T: Source), builder)] struct Options<T> { #[builder(default = T::make())] explicit: T, #[builder(default)] implicit: T }",
    );
    let predicates = predicates(&value);
    assert!(predicates.contains(&"T : Source".to_owned()));
    assert!(!predicates
        .iter()
        .any(|predicate| predicate.contains("default :: Default")));
    assert!(predicates.contains(&"Self : :: core :: marker :: Sized".to_owned()));
    assert!(predicates.contains(&"T : :: core :: marker :: Sized".to_owned()));
}

#[test]
fn ordinary_self_normalization_matches_the_existing_builder_rule() {
    let value = expansion(
        "#[default(builder)] struct Options<T, const N: usize> { #[builder(default = Self::make::<T, N>())] value: T }",
    );
    assert!(body(&value).contains("Options :: < T , N > :: make :: < T , N > ()"));
}

#[test]
fn module_self_and_nested_item_self_are_distinct_from_a_free_receiver() {
    let value = expansion(
        "#[default(builder)] struct Options { #[builder(default = self::factory())] first: u8, #[builder(default = { struct Local; impl Local { fn get(&self) -> Self { Self } } Local.get() })] second: Local }",
    );
    let body = body(&value);
    assert!(body.contains("self :: factory ()"));
    assert!(body.contains("fn get (& self) -> Self { Self }"));
}

#[test]
fn legacy_initializers_keep_owner_control_flow_and_macros_under_the_opt_in() {
    let value = expansion(
        "#[default(builder)] struct Options { #[default({ if stop() { return Self { first: 1, second: 2 }; } old!(Self) })] first: u8, #[builder(default = 3)] second: u8 }",
    );
    let body = body(&value);
    assert!(body.contains("return Self { first : 1 , second : 2 }"));
    assert!(body.contains("old ! (Self)"));
    assert!(body.contains("second : { fn __ergonomics_default_value"));
    assert!(body.contains("__ergonomics_default_value :: < u8 > (| | 3)"));
}

#[test]
fn evaluator_names_are_fresh_against_input_identifiers() {
    let value = expansion(
        "#[default(builder)] struct Options<__ErgonomicsDefaultValue> { #[builder(default = __ergonomics_default_value())] value: u8, #[builder(default)] marker: PhantomData<__ErgonomicsDefaultValue> }",
    );
    let body = body(&value);
    assert!(body.contains("fn __ergonomics_default_value1 < __ErgonomicsDefaultValue1 >"));
    assert!(body.contains("(| | __ergonomics_default_value ())"));
}

#[test]
fn field_docs_and_unrelated_helpers_do_not_enter_the_expression_guard() {
    expansion(
        "#[default(builder)] struct Options { #[doc = \"Readable field\"] #[get(copy)] #[with] #[builder(default = 3)] value: u8 }",
    );
}

#[test]
fn an_empty_named_record_needs_no_generated_policy() {
    let value = expansion("#[default(builder)] struct Options {}");
    assert_eq!(body(&value), "{ Self { } }");
}

#[test]
fn empty_statements_do_not_hide_any_expression_syntax() {
    expansion("#[default(builder)] struct Options { #[builder(default = { ; 3 })] value: u8 }");
}

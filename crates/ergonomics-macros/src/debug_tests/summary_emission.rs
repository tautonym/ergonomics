use super::*;

#[test]
fn summaries_are_inline_field_arguments_in_declaration_order() {
    let implementation = expansion(
        "struct Config<T> { #[debug(summary = first)] left: T, middle: bool, #[debug(summary = last)] right: T }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("field (\"left\" , & (first (& self . left)))"));
    assert!(emitted.contains("field (\"right\" , & (last (& self . right)))"));
    assert_eq!(emitted.matches("first (").count(), 1);
    assert_eq!(emitted.matches("last (").count(), 1);
    assert!(emitted.find("first (").unwrap() < emitted.find("self . middle").unwrap());
    assert!(emitted.find("self . middle").unwrap() < emitted.find("last (").unwrap());
    assert_eq!(emitted.matches("let ").count(), 1);
    assert!(!emitted.contains("finish_non_exhaustive"));
}

#[test]
fn enum_summaries_receive_the_existing_borrow_within_their_arm() {
    let implementation = expansion(
        "enum Event<T> { Named { #[debug(summary = named)] value: T }, Tuple(#[debug(skip)] T, #[debug(summary = tuple)] T), Idle }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("value : ref __ergonomics_debug_field0"));
    assert!(emitted.contains("field (\"value\" , & (named (__ergonomics_debug_field0)))"));
    assert!(emitted.contains("Self :: Tuple (_ , ref __ergonomics_debug_field1"));
    assert!(emitted.contains("field (& (tuple (__ergonomics_debug_field1)))"));
    assert_eq!(emitted.matches("named (").count(), 1);
    assert_eq!(emitted.matches("tuple (__").count(), 1);
    assert_eq!(emitted.matches("finish_non_exhaustive ()").count(), 1);
    assert!(predicates(&implementation).is_empty());
}

#[test]
fn summary_paths_keep_the_owner_scope_and_authored_generic_arguments() {
    for path in [
        "summarize",
        "crate::views::summarize",
        "Self::summarize",
        "Self::summarize::<T>",
        "summarize::<T, 3>",
        "<T as View>::summarize",
        "<Self as View<T>>::summarize::<u8>",
    ] {
        let implementation = expansion(&format!("struct Config<T>(#[debug(summary = {path})] T);"));
        let expression_path: syn::ExprPath = syn::parse_str(path).unwrap();
        let expected = quote!(#expression_path(&self.0)).to_string();
        assert!(body(&implementation).contains(&expected), "{path}");
        assert!(predicates(&implementation).is_empty());
    }
}

#[test]
fn only_shown_fields_add_bounds_with_all_four_policies() {
    let implementation = expansion(
        "#[debug(explicit)] struct Config<T, U> { #[debug(skip)] hidden: T, #[debug(summary = summarize)] summary: T, #[debug(redact)] secret: T, #[debug(show)] visible: U }",
    );
    assert_eq!(predicates(&implementation), ["U : :: core :: fmt :: Debug"]);
    let implementation = expansion(
        "#[debug(bound(T: View, Self: Policy))] struct Config<T>(#[debug(summary = Self::summarize)] T);",
    );
    assert_eq!(predicates(&implementation), ["T : View", "Self : Policy"]);
    let implementation = expansion(
        "#[debug(bound())] struct Config<T: ?Sized> where T: View { #[debug(summary = summarize)] value: T }",
    );
    assert_eq!(predicates(&implementation), ["T : View"]);
}

#[test]
fn callback_identifiers_participate_in_fresh_name_selection() {
    let implementation = expansion(
        "enum Config<T> { Value { #[debug(summary = __ergonomics_debug_builder0)] first: T, #[debug(summary = __ergonomics_debug_formatter0)] second: T, #[debug(summary = __ergonomics_debug_field0)] third: T } }",
    );
    let emitted = implementation.to_token_stream().to_string();
    assert!(emitted.contains("__ergonomics_debug_formatter1 : & mut"));
    assert!(emitted.contains("let mut __ergonomics_debug_builder1"));
    assert!(emitted.contains("ref __ergonomics_debug_field1"));
    assert!(!emitted.contains("ref __ergonomics_debug_field0"));
}

#[test]
fn raw_summary_fields_keep_readable_labels_and_unsized_borrows() {
    let implementation =
        expansion("struct r#type<T: ?Sized> { #[debug(summary = Self::r#match)] r#loop: T }");
    let emitted = body(&implementation);
    assert!(emitted.contains("debug_struct (\"type\")"));
    assert!(emitted.contains("field (\"loop\" , & (Self :: r#match (& self . r#loop)))"));
    assert!(predicates(&implementation).is_empty());
}

#[test]
fn summaries_add_no_runtime_helpers_dependencies_or_conversions() {
    let emitted =
        expand(syn::parse_str("struct Config<T>(#[debug(summary = summarize)] T);").unwrap())
            .unwrap()
            .to_string();
    assert!(emitted.contains(":: core :: fmt :: Debug for Config"));
    assert!(emitted.contains("-> :: core :: fmt :: Result"));
    for forbidden in [
        ":: std", ":: alloc", "clone", "unwrap", "await", "unsafe", "allow",
    ] {
        assert!(!emitted.contains(forbidden), "{forbidden}");
    }
    assert!(!body(&expansion(
        "struct Config<T>(#[debug(summary = summarize)] T);"
    ))
    .contains("trait "));
}

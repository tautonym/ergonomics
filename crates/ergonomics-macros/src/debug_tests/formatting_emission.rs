use super::*;

#[test]
fn renamed_redactions_never_read_or_bind_the_source() {
    let implementation = expansion(
        "#[debug(explicit)] struct C<T> { #[debug(rename = \"credentials\", redact)] secret: T }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("field (\"credentials\" , & \"[redacted]\")"));
    assert!(!emitted.contains("secret"));
    assert!(predicates(&implementation).is_empty());
    let implementation =
        expansion("enum C<T> { Value { #[debug(redact, rename = \"credentials\")] secret: T } }");
    let emitted = body(&implementation);
    assert!(emitted.contains("secret : _"));
    assert!(!emitted.contains("ref "));
    assert!(predicates(&implementation).is_empty());
}

#[test]
fn renamed_summaries_and_shown_fields_keep_access_and_bound_behavior() {
    let implementation = expansion(
        "struct C<T, U> { #[debug(summary = summarize, rename = \"count\")] first: T, #[debug(rename = \"visible\")] second: U }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("field (\"count\" , & (summarize (& self . first)))"));
    assert!(emitted.contains("field (\"visible\" , & & self . second)"));
    assert_eq!(predicates(&implementation), ["U : :: core :: fmt :: Debug"]);
    assert!(!emitted.contains("finish_non_exhaustive"));
}

#[test]
fn non_exhaustive_changes_finishing_without_hiding_visible_fields() {
    for declaration in [
        "struct C { value: u8 }",
        "struct C(u8);",
        "struct C {}",
        "struct C();",
    ] {
        let emitted = body(&expansion(&format!(
            "#[debug(non_exhaustive)] {declaration}"
        )));
        assert_eq!(emitted.matches("finish_non_exhaustive ()").count(), 1);
        assert!(!emitted.contains(". finish ()"));
    }
    let emitted = body(&expansion(
        "#[debug(non_exhaustive)] enum C { Unit, Named { value: u8 }, Tuple(u8) }",
    ));
    assert_eq!(emitted.matches("finish_non_exhaustive ()").count(), 2);
    assert!(emitted.contains("write_str (\"Unit\")"));
    assert_eq!(emitted.matches(". field (").count(), 2);
}

#[test]
fn flattened_summaries_borrow_once_and_format_only_selected_members() {
    let implementation = expansion(
        "#[debug(explicit)] struct C<T> { #[debug(summary = summarize, flatten(second, first))] source: T }",
    );
    let emitted = body(&implementation);
    assert_eq!(emitted.matches("summarize (& self . source)").count(), 1);
    assert!(emitted.contains("let __ergonomics_debug_summary0 = summarize"));
    assert!(emitted.contains("field (\"second\" , & & __ergonomics_debug_summary0 . second)"));
    assert!(emitted.contains("field (\"first\" , & & __ergonomics_debug_summary0 . first)"));
    assert!(emitted.find("field (\"second\"").unwrap() < emitted.find("field (\"first\"").unwrap());
    assert!(!emitted.contains("field (\"source\""));
    assert!(!emitted.contains("finish_non_exhaustive"));
    assert!(predicates(&implementation).is_empty());
}

#[test]
fn flattened_enum_summaries_use_the_matched_shared_borrow() {
    let implementation = expansion(
        "enum C<T> { Named { #[debug(summary = Self::summarize, flatten(name))] source: T }, Unit }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("source : ref __ergonomics_debug_field0"));
    assert!(emitted.contains("Self :: summarize (__ergonomics_debug_field0)"));
    assert!(!emitted.contains("Self :: summarize (&"));
    assert!(predicates(&implementation).is_empty());
}

#[test]
fn flattened_views_are_scoped_at_the_original_field_position() {
    let implementation = expansion(
        "struct C<T> { before: bool, #[debug(summary = summarize, flatten(name, count))] source: T, after: bool }",
    );
    let [syn::ImplItem::Fn(method)] = implementation.items.as_slice() else {
        panic!("Debug method");
    };
    let syn::Stmt::Expr(syn::Expr::Block(group), None) = &method.block.stmts[2] else {
        panic!("one scoped flattened group after builder initialization and first field");
    };
    assert_eq!(group.block.stmts.len(), 3);
    assert!(matches!(group.block.stmts[0], syn::Stmt::Local(_)));
    assert_eq!(method.block.stmts.len(), 5);
    let emitted = body(&implementation);
    assert!(emitted.find("self . before").unwrap() < emitted.find("summarize (").unwrap());
    assert!(emitted.find("summarize (").unwrap() < emitted.find("self . after").unwrap());
}

#[test]
fn flattened_raw_members_have_unraw_labels_and_hygienic_locals() {
    let implementation = expansion(
        "struct C<T> { #[debug(summary = __ergonomics_debug_summary0, flatten(r#type))] value: T }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("let __ergonomics_debug_summary1 = __ergonomics_debug_summary0"));
    assert!(emitted.contains("field (\"type\" , & & __ergonomics_debug_summary1 . r#type)"));
}

#[test]
fn modifiers_preserve_authored_bounds_and_core_only_expansion() {
    let implementation = expansion(
        "#[debug(non_exhaustive, bound(T: View))] struct C<T> { #[debug(summary = Self::view::<T>, flatten(name))] value: T }",
    );
    assert_eq!(predicates(&implementation), ["T : View"]);
    let emitted = body(&implementation);
    for forbidden in [
        ":: std", ":: alloc", "clone", "unwrap", "unsafe", "allow", "trait ",
    ] {
        assert!(!emitted.contains(forbidden));
    }
}

#[test]
fn renamed_labels_are_literal_data() {
    let emitted = body(&expansion(
        r###"struct C { #[debug(rename = r#"{value}\n"#)] value: bool }"###,
    ));
    assert!(emitted.contains("{value}"));
    assert!(emitted.contains("self . value"));
    assert!(!emitted.contains("format_args"));
}

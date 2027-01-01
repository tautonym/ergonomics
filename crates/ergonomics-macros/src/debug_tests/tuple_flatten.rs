use super::*;

#[test]
fn tuple_wrappers_use_named_output_from_one_borrowed_summary() {
    let implementation =
        expansion("struct Registry<T>(#[debug(summary = summarize, flatten(count, name))] T);");
    let emitted = body(&implementation);
    assert!(emitted.contains("debug_struct (\"Registry\")"));
    assert!(!emitted.contains("debug_tuple"));
    assert_eq!(emitted.matches("summarize (& self . 0)").count(), 1);
    assert!(emitted.contains("field (\"count\" , & & __ergonomics_debug_summary0 . count)"));
    assert!(emitted.contains("field (\"name\" , & & __ergonomics_debug_summary0 . name)"));
    assert!(predicates(&implementation).is_empty());
}

#[test]
fn multiple_tuple_groups_keep_order_scope_and_original_member_indices() {
    let implementation = expansion(
        "struct C<T>(#[debug(omit)] T, #[debug(summary = first, flatten(a))] T, #[debug(skip)] T, #[debug(summary = second, flatten(b))] T);",
    );
    let emitted = body(&implementation);
    assert!(!emitted.contains("self . 0"));
    assert!(!emitted.contains("self . 2"));
    assert_eq!(emitted.matches("first (& self . 1)").count(), 1);
    assert_eq!(emitted.matches("second (& self . 3)").count(), 1);
    assert!(emitted.find("first (").unwrap() < emitted.find("second (").unwrap());
    assert!(emitted.contains("finish_non_exhaustive ()"));
    let [syn::ImplItem::Fn(method)] = implementation.items.as_slice() else {
        panic!("Debug method");
    };
    assert_eq!(method.block.stmts.len(), 4);
    for statement in &method.block.stmts[1..3] {
        let syn::Stmt::Expr(syn::Expr::Block(group), None) = statement else {
            panic!("each view has its own scope");
        };
        assert_eq!(group.block.stmts.len(), 2);
        assert!(matches!(group.block.stmts[0], syn::Stmt::Local(_)));
    }
}

#[test]
fn tuple_variants_flatten_independently_and_preserve_wildcards() {
    let implementation = expansion(
        "enum C<T> { Flattened(#[debug(omit)] T, #[debug(summary = Self::view, flatten(name))] T), Ordinary(bool), Unit }",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("Self :: Flattened (_ , ref __ergonomics_debug_field0 ,)"));
    assert_eq!(
        emitted
            .matches("Self :: view (__ergonomics_debug_field0)")
            .count(),
        1
    );
    assert!(emitted.contains("debug_struct (\"Flattened\")"));
    assert!(emitted.contains("debug_tuple (\"Ordinary\")"));
    assert!(emitted.contains("write_str (\"Unit\")"));
    assert!(!emitted.contains("finish_non_exhaustive"));
    assert_eq!(
        predicates(&implementation),
        ["bool : :: core :: fmt :: Debug"]
    );
}

#[test]
fn flattened_tuples_reject_each_positional_output_policy_in_either_order() {
    for positional in [
        "u8",
        "#[debug(show)] u8",
        "#[debug(redact)] u8",
        "#[debug(summary = view)] u8",
    ] {
        let flattened = "#[debug(summary = view, flatten(name))] u8";
        for fields in [
            format!("{flattened}, {positional}"),
            format!("{positional}, {flattened}"),
        ] {
            for declaration in [
                format!("struct C({fields});"),
                format!("enum C {{ Value({fields}) }}"),
            ] {
                assert!(
                    error(&declaration).contains("Debug tuple flatten requires every output field"),
                    "{declaration}"
                );
            }
        }
    }
}

#[test]
fn tuple_output_labels_are_unique_across_all_groups_per_shape() {
    for members in ["name", "r#name"] {
        let fields = format!("#[debug(summary = first, flatten(name))] u8, #[debug(omit)] u8, #[debug(summary = second, flatten({members}))] u8");
        for declaration in [
            format!("struct C({fields});"),
            format!("enum C {{ Value({fields}) }}"),
        ] {
            assert!(error(&declaration).contains("duplicate Debug output label"));
        }
    }
    expansion("enum C { First(#[debug(summary = first, flatten(name))] u8), Second(#[debug(summary = second, flatten(name))] u8) }");
}

#[test]
fn tuple_omission_stays_silent_until_the_container_requests_a_marker() {
    let declaration = "struct C<T>(#[debug(summary = view, flatten(r#type))] T, #[debug(omit)] T);";
    let emitted = body(&expansion(declaration));
    assert!(emitted.contains("field (\"type\""));
    assert!(emitted.contains(". r#type)"));
    assert!(!emitted.contains("finish_non_exhaustive"));
    assert!(body(&expansion(&format!(
        "#[debug(non_exhaustive)] {declaration}"
    )))
    .contains("finish_non_exhaustive ()"));
}

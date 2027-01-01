use super::expansion;

#[test]
fn every_selected_tuple_getter_requires_its_own_name() {
    for attribute in [
        "get",
        "get()",
        "get(copy)",
        "get(clone)",
        "get(deref)",
        "get(option_ref)",
        "get(option_deref)",
        "get(vis = pub(crate))",
    ] {
        let source = format!("struct Tuple(#[{attribute}] Option<String>);");
        let error = expansion(&source).unwrap_err().to_string();
        assert!(error.starts_with("Access supports structs with named fields"));
        assert!(error.contains("tuple #[get] requires `name = method_name`"));
    }
}

#[test]
fn tuple_getter_and_projection_do_not_inherit_each_others_names() {
    for (source, helper) in [
        ("struct Tuple(#[get(name = read)] #[into] String);", "into"),
        ("struct Tuple(#[get] #[into(name = take)] String);", "get"),
        ("struct Tuple(#[into(vis = pub(crate))] String);", "into"),
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert!(error.contains(&format!("tuple #[{helper}] requires `name = method_name`")));
    }
}

#[test]
fn missing_tuple_names_are_reported_for_both_selected_operations() {
    let errors = expansion("struct Tuple(#[get] #[into] String);").unwrap_err();
    let output = errors.to_compile_error().to_string();
    assert_eq!(output.matches("compile_error").count(), 2);
    assert!(output.contains("tuple #[get] requires"));
    assert!(output.contains("tuple #[into] requires"));
}

#[test]
fn tuple_method_name_collisions_remain_normalized_across_operations() {
    for source in [
        "struct Tuple(#[get(name = same)] u8, #[get(name = same)] u8);",
        "struct Tuple(#[get(name = same)] #[into(name = same)] String);",
        "struct Tuple(#[into(name = same)] String, #[get(name = same)] u8);",
        "struct Tuple(#[get(name = r#same)] u8, #[into(name = same)] u8);",
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert_eq!(error, "Access would generate `same` more than once");
    }
}

#[test]
fn remaining_tuple_conditionals_are_rejected_even_on_unselected_fields() {
    for source in [
        "struct Tuple(#[cfg(any())] u8, #[get(name = read)] u8);",
        "struct Tuple(#[get(name = read)] u8, #[cfg(any())] u8);",
        "struct Tuple(#[cfg(any())] #[get(name = read)] u8);",
        "struct Tuple(#[cfg_attr(any(), allow(dead_code))] u8, #[into(name = take)] u8);",
        "struct Tuple(#[into(name = take)] u8, #[cfg_attr(any(), allow(dead_code))] u8);",
        "struct Tuple(#[cfg(any())] u8);",
        "struct Tuple(#[cfg_attr(any(), allow(dead_code))] u8);",
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert_eq!(error, "Access does not support remaining conditional attributes on tuple fields; gate the entire tuple struct instead");
    }
}

#[test]
fn malformed_tuple_names_are_not_inferred_or_reinterpreted() {
    for source in [
        "struct Tuple(#[get(name = \"read\")] u8);",
        "struct Tuple(#[into(name = 0)] u8);",
        "struct Tuple(#[get(name = read::field)] u8);",
        "struct Tuple(#[into(name)] u8);",
        "struct Tuple(#[get(name = read, name = other)] u8);",
        "struct Tuple(#[into(name = take, name = other)] u8);",
    ] {
        assert!(expansion(source).is_err(), "{source}");
    }
}

#[test]
fn tuple_fields_keep_existing_qualifier_and_optional_mode_rejections() {
    for (source, message) in [
        (
            "struct Tuple(#[get(name = read, clone, const_fn)] String);",
            "`const_fn` requires",
        ),
        (
            "struct Tuple(#[get(name = read, receiver = self)] u8);",
            "`receiver = self` requires",
        ),
        (
            "struct Tuple(#[get(name = read, option_ref)] String);",
            "requires an Option<T> field",
        ),
        (
            "struct Tuple(#[into(name = take, const_fn)] u8);",
            "unknown into option",
        ),
        (
            "struct Tuple(#[get(name = read, copy, clone)] u8);",
            "getter modes cannot be combined",
        ),
        (
            "struct Tuple(#[get(name = read, vis = \"pub\")] u8);",
            "visibility",
        ),
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[test]
fn tuple_support_does_not_relax_other_shape_or_layout_rejections() {
    for source in [
        "struct Unit;",
        "enum Choice { Tuple(u8) }",
        "union Choice { value: u8 }",
    ] {
        assert_eq!(
            expansion(source).unwrap_err().to_string(),
            "Access supports structs with named fields"
        );
    }
    for source in [
        "#[repr(packed)] struct Tuple(#[get(name = read)] u8);",
        "#[repr(C, packed(2))] struct Tuple(#[into(name = take)] u32);",
    ] {
        assert_eq!(
            expansion(source).unwrap_err().to_string(),
            "Access does not support #[repr(packed)] structs"
        );
    }
}

#[test]
fn tuple_helper_placement_and_duplicates_keep_focused_diagnostics() {
    for (source, message) in [
        (
            "#[get(name = read)] struct Tuple(u8);",
            "on individual fields",
        ),
        (
            "#[into(name = take)] struct Tuple(u8);",
            "on individual fields",
        ),
        (
            "struct Tuple(#[get(name = read)] #[get(name = other)] u8);",
            "use one #[get(...)]",
        ),
        (
            "struct Tuple(#[into(name = take)] #[into(name = other)] u8);",
            "use one #[into(...)]",
        ),
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

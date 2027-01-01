use super::*;

#[test]
fn named_hidden_tuples_use_native_named_finish_without_access_or_bounds() {
    for (policy, finish) in [("skip", "finish_non_exhaustive"), ("omit", "finish")] {
        let implementation = expansion(&format!(
            "#[debug(named)] struct Handle<T: ?Sized>(#[debug({policy})] T);"
        ));
        let emitted = body(&implementation);
        assert!(emitted.contains("debug_struct (\"Handle\")"));
        assert!(emitted.contains(&format!(". {finish} ()")));
        assert!(!emitted.contains("debug_tuple"));
        assert!(!emitted.contains("self . 0"));
        assert!(!emitted.contains(". field ("));
        assert!(predicates(&implementation).is_empty());
    }
    let emitted = body(&expansion(
        "#[debug(named, non_exhaustive)] struct Handle<T>(#[debug(omit)] T);",
    ));
    assert!(emitted.contains("finish_non_exhaustive ()"));
}

#[test]
fn named_flag_does_not_change_unmarked_hidden_tuple_output() {
    for policy in ["skip", "omit"] {
        let emitted = body(&expansion(&format!(
            "struct Handle<T>(#[debug({policy})] T);"
        )));
        assert!(emitted.contains("debug_tuple (\"Handle\")"));
        assert!(!emitted.contains("debug_struct"));
    }
}

#[test]
fn named_enum_tuples_preserve_named_and_unit_variant_shapes() {
    let implementation = expansion(
        "#[debug(named)] enum Event<T> { Hidden(#[debug(skip)] T), Silent(#[debug(omit)] T), Empty(), Named { count: u8 }, Idle }",
    );
    let emitted = body(&implementation);
    for label in ["Hidden", "Silent", "Empty", "Named"] {
        assert!(emitted.contains(&format!("debug_struct (\"{label}\")")));
    }
    assert!(emitted.contains("Self :: Hidden (_ ,)"));
    assert!(emitted.contains("Self :: Silent (_ ,)"));
    assert!(emitted.contains("write_str (\"Idle\")"));
    assert!(!emitted.contains("debug_tuple"));
    assert_eq!(emitted.matches("finish_non_exhaustive ()").count(), 1);
    assert_eq!(
        predicates(&implementation),
        ["u8 : :: core :: fmt :: Debug"]
    );
}

#[test]
fn named_mode_accepts_flattened_output_and_authored_bounds() {
    let implementation = expansion(
        "#[debug(named, explicit, bound(T: View))] struct Registry<T>(#[debug(omit)] T, #[debug(summary = view, flatten(count))] T);",
    );
    let emitted = body(&implementation);
    assert!(emitted.contains("debug_struct (\"Registry\")"));
    assert!(emitted.contains("view (& self . 1)"));
    assert!(emitted.contains("field (\"count\""));
    assert!(!emitted.contains("self . 0"));
    assert_eq!(predicates(&implementation), ["T : View"]);
}

#[test]
fn named_mode_rejects_every_positional_output_policy() {
    for field in [
        "u8",
        "#[debug(show)] u8",
        "#[debug(redact)] u8",
        "#[debug(redact, unquoted)] u8",
        "#[debug(summary = view)] u8",
    ] {
        for declaration in [
            format!("#[debug(named)] struct C({field});"),
            format!("#[debug(named)] enum C {{ Unit, Value({field}) }}"),
        ] {
            assert!(
                error(&declaration).contains("Debug named tuple requires every output field"),
                "{declaration}"
            );
        }
    }
}

#[test]
fn named_flag_requires_a_tuple_shape_and_valid_attribute_location() {
    for declaration in [
        "struct C;",
        "struct C {}",
        "enum C {}",
        "enum C { A, B {} }",
    ] {
        assert!(error(&format!("#[debug(named)] {declaration}"))
            .contains("Debug named requires at least one tuple shape"));
    }
    expansion("#[debug(named)] struct C();");
    expansion("#[debug(named)] enum C { Value() }");
    assert!(error("struct C { #[debug(named)] value: u8 }").contains("unknown Debug field option"));
    assert!(error("enum C { #[debug(named)] Value(u8) }").contains("unknown Debug variant option"));
}

#[test]
fn named_is_one_flag_and_does_not_enable_tuple_field_renaming() {
    for option in ["named = true", "named()", "named(value)"] {
        assert!(error(&format!("#[debug({option})] struct C();")).contains("named is a flag"));
    }
    assert!(error("#[debug(named, named)] struct C();").contains("duplicate Debug named option"));
    assert!(
        error("#[debug(named)] struct C(#[debug(omit, rename = \"hidden\")] u8);")
            .contains("Debug rename requires a named output field")
    );
}

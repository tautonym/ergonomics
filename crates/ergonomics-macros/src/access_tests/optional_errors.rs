use super::expansion;

#[test]
fn optional_modes_reject_aliases_non_option_shapes_and_malformed_paths() {
    for ty in [
        "T",
        "String",
        "Maybe<T>",
        "Vec<T>",
        "&Option<T>",
        "(Option<T>,)",
        "Option",
        "Option<T, T>",
        "Option<'a>",
        "Option<Item = T>",
        "other::Option<T>",
        "<T as Source>::Option<T>",
        "core::<T>::option::Option<T>",
    ] {
        for mode in ["option_ref", "option_deref"] {
            let source = format!("struct Value<T> {{ #[get({mode})] value: {ty} }}");
            let error = expansion(&source).unwrap_err().to_string();
            let message = format!("get `{mode}` requires an Option<T> field");
            assert!(error.contains(&message), "{source}: {error}");
        }
    }
}

#[test]
fn optional_modes_are_exclusive_with_each_other_and_ownership_modes() {
    for mode in ["option_ref", "option_deref"] {
        for other in ["copy", "clone", "deref", "option_ref", "option_deref"] {
            let options = format!("{mode}, {other}");
            let source = format!("struct Value {{ #[get({options})] value: Option<String> }}");
            let error = expansion(&source).unwrap_err().to_string();
            let message = if mode == other {
                format!("duplicate getter mode `{mode}`")
            } else {
                "getter modes cannot be combined".to_owned()
            };
            assert!(error.contains(&message), "{source}: {error}");
        }
    }
}

#[test]
fn optional_modes_reject_values_const_and_value_receivers_in_either_order() {
    for mode in ["option_ref", "option_deref"] {
        for suffix in [" = true", "()", "(true)"] {
            let source = format!("struct Value {{ #[get({mode}{suffix})] value: Option<u8> }}");
            let error = expansion(&source).unwrap_err().to_string();
            assert!(error.contains(&format!("`{mode}` is a flag and takes no value")));
        }
        for (qualifier, message) in [
            (
                "const_fn",
                "`const_fn` requires an exact borrow or `copy` getter",
            ),
            (
                "receiver = self",
                "`receiver = self` requires a `copy` getter",
            ),
        ] {
            for options in [
                format!("{mode}, {qualifier}"),
                format!("{qualifier}, {mode}"),
            ] {
                let source = format!("struct Value {{ #[get({options})] value: Option<u8> }}");
                let error = expansion(&source).unwrap_err().to_string();
                assert!(error.contains(message), "{source}: {error}");
            }
        }
    }
}

#[test]
fn invalid_optional_fields_report_independent_errors_together() {
    let error = expansion(
        "struct Value {
            #[get(option_ref)] first: String,
            #[get(option_deref)] second: Vec<u8>,
        }",
    )
    .unwrap_err()
    .into_compile_error()
    .to_string();
    assert!(error.contains("get `option_ref` requires an Option<T> field"));
    assert!(error.contains("get `option_deref` requires an Option<T> field"));
}

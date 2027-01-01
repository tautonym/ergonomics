use super::*;

#[test]
fn display_forwards_the_owner_and_original_formatter_once() {
    for declaration in [
        "struct Wrapper<T: ?Sized>(T);",
        "struct Config<T> { value: T }",
        "struct Empty;",
        "enum Failure<E> { Application(E), Deadline }",
        "enum Never {}",
    ] {
        let implementation = expansion(&format!("#[debug(display)] {declaration}"));
        let emitted = body(&implementation);
        assert_eq!(
            emitted,
            "{ :: core :: fmt :: Display :: fmt (self , __ergonomics_debug_formatter0) }"
        );
        assert_eq!(
            predicates(&implementation),
            ["Self : :: core :: fmt :: Display"]
        );
        assert!(implementation
            .attrs
            .iter()
            .any(|attribute| attribute.path().is_ident("automatically_derived")));
    }
}

#[test]
fn display_bounds_keep_original_predicates_and_existing_replacement_semantics() {
    let implementation =
        expansion("#[debug(display)] struct C<'a, T: ?Sized, const N: usize>(&'a T) where T: 'a;");
    assert_eq!(
        predicates(&implementation),
        ["T : 'a", "Self : :: core :: fmt :: Display"]
    );
    let implementation =
        expansion("#[debug(display)] struct C<T>(T) where Self: ::core::fmt::Display;");
    assert_eq!(
        predicates(&implementation),
        ["Self : :: core :: fmt :: Display"]
    );
    let implementation = expansion("#[debug(display, bound(T: Marker))] struct C<T>(T);");
    assert_eq!(predicates(&implementation), ["T : Marker"]);
    let implementation = expansion("#[debug(display, bound())] struct C<T>(T);");
    assert!(predicates(&implementation).is_empty());
}

#[test]
fn display_rejects_conflicting_container_modes_in_either_order() {
    for mode in ["explicit", "non_exhaustive", "named"] {
        for options in [format!("display, {mode}"), format!("{mode}, display")] {
            assert!(error(&format!("#[debug({options})] struct C(u8);"))
                .contains("Debug display cannot be combined"));
        }
    }
}

#[test]
fn display_rejects_every_surviving_field_debug_attribute() {
    for attribute in [
        "#[debug]",
        "#[debug()]",
        "#[debug(show)]",
        "#[debug(redact, unquoted)]",
        "#[debug(skip)]",
        "#[debug(omit)]",
        "#[debug(summary = summarize, flatten(count))]",
        "#[debug(rename = \"safe\")]",
    ] {
        for declaration in [
            format!("struct C({attribute} u8);"),
            format!("enum C {{ Value {{ {attribute} value: u8 }} }}"),
        ] {
            assert!(error(&format!("#[debug(display)] {declaration}"))
                .contains("Debug display forwards the whole value; field #[debug(...)] policies are not allowed"));
        }
    }
    expansion("#[debug(display)] enum C { #[error(\"failed\")] Value(#[source] u8) }");
}

#[test]
fn display_is_one_container_flag_and_adds_no_field_mode() {
    for option in ["display = true", "display()", "display(value)"] {
        assert!(error(&format!("#[debug({option})] struct C;")).contains("display is a flag"));
    }
    assert!(
        error("#[debug(display, display)] struct C;").contains("duplicate Debug display option")
    );
    assert!(error("struct C(#[debug(display)] u8);").contains("unknown Debug field option"));
    assert!(error("enum C { #[debug(display)] Value }").contains("unknown Debug variant option"));
}

#[test]
fn display_keeps_shape_conditional_and_generic_attribute_validation() {
    for (declaration, message) in [
        ("union C { value: u8 }", "not unions"),
        (
            "#[repr(packed)] struct C(u8);",
            "does not support #[repr(packed)]",
        ),
        (
            "struct C(#[cfg(any())] u8);",
            "remaining conditional attributes",
        ),
        (
            "struct C<#[debug(omit)] T>(T);",
            "Debug policies are not supported on generic parameters",
        ),
    ] {
        assert!(error(&format!("#[debug(display)] {declaration}")).contains(message));
    }
}

#[test]
fn display_hygiene_avoids_authored_names_without_runtime_helpers() {
    let emitted = expand(syn::parse_str(
        "#[debug(display)] struct C<__ergonomics_debug_formatter0>(__ergonomics_debug_formatter0);",
    ).unwrap()).unwrap().to_string();
    assert!(emitted.contains("__ergonomics_debug_formatter1 : & mut"));
    for forbidden in [
        ":: std",
        ":: alloc",
        "allow",
        "format !",
        "debug_struct",
        "self . 0",
    ] {
        assert!(!emitted.contains(forbidden), "{forbidden}");
    }
}

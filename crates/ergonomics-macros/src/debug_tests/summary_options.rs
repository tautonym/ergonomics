use super::*;

#[test]
fn explicit_mode_accepts_skip_and_summary_as_complete_policies() {
    for declaration in [
        "#[debug(explicit)] struct Config<T> { #[debug(skip)] hidden: T, #[debug(summary = summarize)] value: T }",
        "#[debug(explicit)] struct Config<T>(#[debug(summary = Self::summarize)] T, #[debug(skip)] T);",
        "#[debug(explicit)] enum Config<T> { Named { #[debug(skip)] hidden: T }, Tuple(#[debug(summary = summarize)] T), Unit }",
    ] {
        expansion(declaration);
    }
    assert!(
        error("#[debug(explicit)] struct Config<T>(#[debug(summary = summarize)] T, T);")
            .contains("Debug explicit mode requires")
    );
}

#[test]
fn new_policies_are_exclusive_with_each_other_and_existing_policies() {
    for policy in [
        "skip, skip",
        "skip, show",
        "show, skip",
        "skip, redact",
        "redact, skip",
        "summary = summarize, summary = summarize",
        "summary = summarize, show",
        "show, summary = summarize",
        "summary = summarize, redact",
        "redact, summary = summarize",
        "summary = summarize, skip",
        "skip, summary = summarize",
    ] {
        assert!(
            error(&format!("struct Config {{ #[debug({policy})] value: u8 }}"))
                .contains("select exactly one Debug field policy"),
            "{policy}"
        );
    }
    for attributes in [
        "#[debug(skip)] #[debug(summary = summarize)]",
        "#[debug(summary = summarize)] #[debug(summary = other)]",
    ] {
        assert!(error(&format!("struct Config({attributes} u8);"))
            .contains("use one #[debug(...)] attribute per field"));
    }
}

#[test]
fn skip_is_a_flag_and_summary_requires_a_path_value() {
    for (policy, diagnostic) in [
        ("skip = true", "skip is a flag"),
        ("skip()", "skip is a flag"),
        ("summary", "summary requires a function path"),
        ("summary(summarize)", "summary requires a function path"),
        (
            "summary = summarize()",
            "Debug summary requires an attribute-free function path",
        ),
        (
            "summary = |value| value",
            "Debug summary requires an attribute-free function path",
        ),
        (
            "summary = \"summarize\"",
            "Debug summary requires an attribute-free function path",
        ),
        (
            "summary = 7",
            "Debug summary requires an attribute-free function path",
        ),
        (
            "summary = (summarize)",
            "Debug summary requires an attribute-free function path",
        ),
        (
            "summary = make!()",
            "Debug summary requires an attribute-free function path",
        ),
    ] {
        assert!(
            error(&format!("struct Config(#[debug({policy})] u8);")).contains(diagnostic),
            "{policy}"
        );
    }
}

#[test]
fn new_policies_remain_field_only() {
    for declaration in [
        "#[debug(skip)] struct Config;",
        "#[debug(summary = summarize)] struct Config;",
    ] {
        assert!(error(declaration).contains("unknown Debug type option"));
    }
    for declaration in [
        "enum Config { #[debug(skip)] Value(u8) }",
        "enum Config { #[debug(summary = summarize)] Value(u8) }",
    ] {
        assert!(error(declaration).contains("unknown Debug variant option"));
    }
    for declaration in [
        "struct Config<#[debug(skip)] T>(T);",
        "struct Config<#[debug(summary = summarize)] T>(T);",
    ] {
        assert!(
            error(declaration).contains("Debug policies are not supported on generic parameters")
        );
    }
}

#[test]
fn callback_path_attributes_are_rejected_at_every_depth() {
    for path in [
        "#[allow(dead_code)] summarize",
        "summarize::<{ #[allow(dead_code)] 1 }>",
        "summarize::<{ #[cfg(any())] const VALUE: usize = 1; 1 }>",
    ] {
        assert!(
            error(&format!("struct Config(#[debug(summary = {path})] u8);"))
                .contains("attributes inside the callback path"),
            "{path}"
        );
    }
}

#[test]
fn callback_paths_reject_opaque_macros_nested_in_types_or_consts() {
    for path in [
        "summarize::<type_macro!()>",
        "summarize::<{ value_macro!() }>",
        "<type_macro!() as View>::summarize",
    ] {
        assert!(
            error(&format!("struct Config(#[debug(summary = {path})] u8);"))
                .contains("opaque macro input"),
            "{path}"
        );
    }
}

#[test]
fn synthesized_opaque_types_and_expressions_are_rejected() {
    let mut path: syn::ExprPath = ::syn::parse_quote!(summarize::<u8>);
    let syn::PathArguments::AngleBracketed(arguments) =
        &mut path.path.segments.last_mut().unwrap().arguments
    else {
        panic!("generic callback path");
    };
    arguments.args[0] = syn::GenericArgument::Type(syn::Type::Verbatim(quote!(opaque)));
    assert!(summary::validate(&path)
        .unwrap_err()
        .to_string()
        .contains("opaque syntax"));

    let mut path: syn::ExprPath = ::syn::parse_quote!(summarize::<{ 3 }>);
    let syn::PathArguments::AngleBracketed(arguments) =
        &mut path.path.segments.last_mut().unwrap().arguments
    else {
        panic!("generic callback path");
    };
    arguments.args[0] = syn::GenericArgument::Const(syn::Expr::Verbatim(quote!(opaque)));
    assert!(summary::validate(&path)
        .unwrap_err()
        .to_string()
        .contains("opaque syntax"));
}

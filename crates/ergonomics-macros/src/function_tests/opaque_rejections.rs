use super::*;

#[test]
fn rejects_wrapped_and_nested_anonymous_inputs() {
    for ty in [
        "Option<impl Copy>",
        "&'static impl AsRef<str>",
        "(impl Copy, u8)",
        "impl Iterator<Item = impl Copy>",
        "impl Iterator<Item: Into<impl Copy>>",
    ] {
        let error = expansion(&format!("fn read(value: {ty}) {{}}"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("function builder impl Trait inputs must be top-level; nested impl Trait is unsupported"), "{ty}: {error}");
    }
}

#[test]
fn rejects_anonymous_input_defaults() {
    for option in ["default", "default = 7"] {
        let error = expansion(&format!(
            "fn read(#[builder({option})] value: impl Copy) {{}}"
        ))
        .unwrap_err()
        .to_string();
        assert!(
            error.contains(
                "impl Trait function inputs are required; builder defaults are unsupported"
            ),
            "{option}: {error}"
        );
    }
}

#[test]
fn rejects_builder_conversion_on_anonymous_inputs() {
    let error = expansion("fn read(#[builder(into)] value: impl Into<String>) {}")
        .unwrap_err()
        .to_string();
    assert!(error.contains("impl Trait function inputs do not support #[builder(into)]; put Into<T> in the authored bound"));
}

#[test]
fn rejects_unsized_anonymous_values() {
    let error = expansion("fn read(value: impl AsRef<str> + ?Sized) {}")
        .unwrap_err()
        .to_string();
    assert!(error.contains(
        "impl Trait function inputs require Sized values; ?Sized bounds are unsupported"
    ));
}

#[test]
fn rejects_precise_captures_in_anonymous_bounds() {
    let error = expansion("fn read(value: impl Copy + use<>) {}")
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("impl Trait function inputs do not support precise-capture use<...> bounds")
    );
}

#[test]
fn anonymous_bounds_still_require_explicit_stored_lifetimes() {
    for ty in ["impl AsRef<&str>", "impl Copy + '_"] {
        let error = expansion(&format!("fn read(value: {ty}) {{}}"))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("function builder inputs require explicit named lifetimes"),
            "{ty}: {error}"
        );
    }
}

#[test]
fn anonymous_bounds_reject_type_macros_and_inferred_types() {
    for (ty, expected) in [
        (
            "impl Iterator<Item = Element!()>",
            "signatures do not support type macros",
        ),
        (
            "impl Iterator<Item = _>",
            "signatures require explicit types",
        ),
        ("impl Into<Self>", "cannot refer to Self"),
    ] {
        let error = expansion(&format!("fn read(value: {ty}) {{}}"))
            .unwrap_err()
            .to_string();
        assert!(error.contains(expected), "{ty}: {error}");
    }
}

#[test]
fn constructors_keep_their_anonymous_owner_boundary() {
    let error = crate::constructor::expand(
        TokenStream::new(),
        quote! {
            impl Worker<impl Into<String>> {
                #[builder]
                fn new() -> Self { todo!() }
            }
        },
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("constructor builder owners do not support impl Trait"));
}

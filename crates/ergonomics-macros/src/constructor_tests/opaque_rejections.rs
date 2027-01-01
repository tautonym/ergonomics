use super::*;

fn reject(ty: &str) -> String {
    error(
        format!("impl Store {{ #[builder] fn new(value: {ty}) -> Self {{ todo!() }} }}")
            .parse()
            .unwrap(),
    )
}

#[test]
fn rejects_nested_and_wrapped_anonymous_inputs() {
    for ty in [
        "Option<impl Copy>",
        "&'static impl AsRef<str>",
        "(impl Copy, u8)",
        "impl Iterator<Item = impl Copy>",
        "impl Iterator<Item: Into<impl Copy>>",
    ] {
        assert!(reject(ty).contains("constructor builder impl Trait inputs must be top-level; nested impl Trait is unsupported"), "{ty}");
    }
}

#[test]
fn rejects_defaults_for_anonymous_inputs() {
    for option in ["default", "default = 7"] {
        let source = format!("impl Store {{ #[builder] fn new(#[builder({option})] value: impl Copy) -> Self {{ todo!() }} }}");
        assert!(error(source.parse().unwrap()).contains(
            "impl Trait constructor inputs are required; builder defaults are unsupported"
        ));
    }
}

#[test]
fn rejects_builder_conversion_on_anonymous_inputs() {
    let message = error(quote! {
        impl Store {
            #[builder]
            fn new(#[builder(into)] value: impl Into<String>) -> Self { todo!() }
        }
    });
    assert!(message.contains("impl Trait constructor inputs do not support #[builder(into)]; put Into<T> in the authored bound"));
}

#[test]
fn rejects_unsized_anonymous_inputs() {
    assert!(reject("impl AsRef<str> + ?Sized").contains(
        "impl Trait constructor inputs require Sized values; ?Sized bounds are unsupported"
    ));
}

#[test]
fn rejects_precise_captures_in_anonymous_inputs() {
    assert!(reject("impl Copy + use<>")
        .contains("impl Trait constructor inputs do not support precise-capture use<...> bounds"));
}

#[test]
fn anonymous_bounds_keep_explicit_stored_lifetime_requirements() {
    for ty in ["impl AsRef<&str>", "impl Copy + '_"] {
        assert!(reject(ty).contains("constructor builder inputs require explicit named lifetimes"));
    }
}

#[test]
fn anonymous_bounds_reject_type_macros_and_inference() {
    for (ty, expected) in [
        (
            "impl Iterator<Item = Element!()>",
            "signatures do not support type macros",
        ),
        (
            "impl Iterator<Item = _>",
            "signatures require explicit types",
        ),
    ] {
        assert!(reject(ty).contains(expected), "{ty}");
    }
}

#[test]
fn anonymous_owners_remain_unsupported() {
    for source in [
        "impl Store<impl Copy> { #[builder] fn new() -> Self { todo!() } }",
        "impl Store<Option<impl Copy>> { #[builder] fn new() -> Self { todo!() } }",
    ] {
        assert!(error(source.parse().unwrap()).contains("constructor builder owners do not support impl Trait; use an impl-level named generic parameter"));
    }
}

#[test]
fn anonymous_inputs_do_not_enable_async_constructors() {
    let source = "impl Store { #[builder] async fn new(value: impl Copy) -> Self { todo!() } }";
    assert!(error(source.parse().unwrap()).contains("ordinary synchronous, safe, non-const"));
}

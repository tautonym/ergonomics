use super::*;

fn expansion(source: &str) -> syn::Result<TokenStream> {
    expand(TokenStream::new(), source.parse().unwrap())
}

#[test]
fn expands_supported_functions_into_parseable_rust() {
    for source in [
        "fn ping() {}",
        "pub fn send_email(#[builder(into)] to: String, note: Option<String>) -> usize { to.len() }",
        "pub(crate) fn borrowed<'a, T: ?Sized, const N: usize>(value: &'a T, values: [u8; N]) -> &'a T where T: 'a { value }",
        "async fn work<T>(#[builder(default)] input: T) -> T { input }",
        "fn values<const N: usize>(value: [u8; N]) -> impl Iterator<Item = u8> { value.into_iter() }",
        "fn r#type(r#type: usize) -> usize { r#type }",
        "fn _2d_plot(value: usize) -> usize { value }",
        "fn ___() {}",
        "fn run(callback: fn(&str) -> &str) -> usize { callback(\"hello\").len() }",
        "fn validator(limit: usize) -> impl Fn(&str) -> bool { move |text| text.len() <= limit }",
    ] {
        syn::parse2::<syn::File>(expansion(source).unwrap()).unwrap();
    }
}

#[test]
fn leading_underscores_preserve_valid_and_distinct_builder_names() {
    for (function, expected) in [
        ("read", "ReadBuilder"),
        ("_read", "_ReadBuilder"),
        ("_123", "_123Builder"),
        ("_2d_plot", "_2dPlotBuilder"),
        ("___", "___Builder"),
        ("r#type", "TypeBuilder"),
    ] {
        assert_eq!(
            builder_name(&syn::parse_str::<Ident>(function).unwrap()).to_string(),
            expected,
        );
    }
}

#[test]
fn chooses_named_entry_and_call_without_lifetime_turbofish() {
    let output = expansion("fn borrow<'a, T>(value: &'a T) -> &'a T { value }")
        .unwrap()
        .to_string();
    assert!(output.contains("fn borrow_builder"));
    assert!(output.contains("struct BorrowBuilder"));
    assert!(output.contains("fn call"));
    assert!(output.contains("borrow :: < T >"));
    assert!(!output.contains("borrow :: < 'a"));
    assert!(!output.contains("fn build ("));
}

#[test]
fn build_is_an_available_input_name() {
    expansion("fn request(build: usize) -> usize { build }").unwrap();
}

#[test]
fn rejects_unsupported_signatures_with_focused_errors() {
    for (source, message) in [
        ("const fn value() {}", "safe, non-const Rust functions"),
        ("unsafe fn value() {}", "safe, non-const Rust functions"),
        (
            "extern \"C\" fn value() {}",
            "safe, non-const Rust functions",
        ),
        ("fn value(&self) {}", "self receiver"),
        ("fn value((a, b): (u8, u8)) {}", "simple named parameters"),
        ("fn value(ref item: u8) {}", "simple named parameters"),
        (
            "fn value(item: &str) {}",
            "inputs require explicit named lifetimes",
        ),
        (
            "fn value(item: Cow<'_, str>) {}",
            "inputs require explicit named lifetimes",
        ),
        ("fn value(item: _) {}", "replace _ with a named type"),
        ("fn value(item: kind!()) {}", "do not support type macros"),
        (
            "fn value<'a>(item: &'a str) -> &str { item }",
            "outputs require explicit named lifetimes",
        ),
        (
            "fn value<T>() -> impl Sized + use<T> { () }",
            "precise-capture",
        ),
        ("fn value(call: u8) {}", "generated call() method"),
        (
            "fn value<ValueBuilder>(item: ValueBuilder) {}",
            "conflicts with the generated builder type",
        ),
        (
            "fn value<const value: usize>() {}",
            "same name as the function",
        ),
        (
            "fn value(#[cfg(any())] item: u8) {}",
            "conditional parameter",
        ),
        (
            "fn value<#[cfg(any())] T>(item: T) {}",
            "conditional parameter",
        ),
        (
            "fn value(#[builder(default = Self::default())] item: u8) {}",
            "cannot refer to Self",
        ),
    ] {
        let error = expansion(source).unwrap_err().to_string();
        assert!(error.contains(message), "{source}: {error}");
    }
}

#[path = "function_tests/opaque_inputs.rs"]
mod opaque_inputs;

#[path = "function_tests/opaque_rejections.rs"]
mod opaque_rejections;

#[test]
fn rejects_outer_options_and_preserves_nested_self() {
    assert!(expand(
        quote!(rename = call),
        quote!(
            fn value() {}
        )
    )
    .unwrap_err()
    .to_string()
    .contains("takes no arguments"));
    expansion(
        "fn value(#[builder(default = { struct Local; impl Local { fn value() -> Self { Self } } let _ = Local::value(); 4 })] item: u8) -> u8 { item }",
    )
    .unwrap();
}

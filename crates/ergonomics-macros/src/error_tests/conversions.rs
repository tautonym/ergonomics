use super::*;

fn file(source: &str) -> syn::File {
    syn::parse2(expand_source(source).expect("accepted Error declaration")).unwrap()
}

fn implementation<'a>(file: &'a syn::File, name: &str) -> &'a syn::ItemImpl {
    file.items
        .iter()
        .find_map(|item| match item {
            syn::Item::Impl(item)
                if item
                    .trait_
                    .as_ref()
                    .is_some_and(|(_, path, _)| path.segments.last().unwrap().ident == name) =>
            {
                Some(item)
            }
            _ => None,
        })
        .expect("requested top-level trait implementation")
}

#[test]
fn accepts_conversion_only_on_structs_and_enum_payloads() {
    for source in [
        "#[error(\"rejected\")] struct Failure(#[from(no_source)] String);",
        "#[error(\"rejected: {value}\")] struct Failure { #[from(no_source,)] value: String }",
        "#[error(\"rejected\")] struct Failure<'a>(#[from(no_source)] &'a str);",
        "#[error(\"rejected\")] struct Failure<T: ?Sized>(#[from(no_source)] T);",
        "#[error(\"rejected\")] struct Failure<const N: usize>(#[from(no_source)] [u8; N]);",
        "enum Failure { #[error(\"rejected\")] Named { #[from(no_source)] value: String }, #[error(\"code\")] Code(#[from(no_source)] u8) }",
    ] {
        file(source);
    }
}

#[test]
fn the_owned_conversion_matches_the_existing_from_expansion() {
    for source in [
        "#[error(\"rejected\")] struct Failure(#[from] String);",
        "#[error(\"rejected\")] struct Failure<T> { #[from] r#type: T }",
        "#[error(\"rejected\")] struct Failure<'a, T: ?Sized>(#[from] &'a T);",
        "#[error(\"rejected\")] struct Failure<T, const N: usize>(#[from] T::Item) where T: Source<N>;",
        "enum Failure<T> { #[error(\"rejected\")] Value(#[from] T) }",
    ] {
        let before = file(source);
        let after = file(&source.replace("#[from]", "#[from(no_source)]"));
        assert_eq!(
            implementation(&before, "From"),
            implementation(&after, "From")
        );
    }
}

#[test]
fn error_and_display_match_a_payload_without_a_source_annotation() {
    for source in [
        "#[error(\"rejected: {0}\")] struct Failure(#[from(no_source)] String);",
        "#[error(\"rejected\")] struct Failure<T: ?Sized> { #[from(no_source)] value: T }",
        "#[error(\"rejected: {0}\")] struct Failure<'a>(#[from(no_source)] &'a str);",
        "enum Failure { #[error(\"rejected\")] Value(#[from(no_source)] u8), #[error(\"empty\")] Empty }",
    ] {
        let plain = file(&source.replace("#[from(no_source)]", ""));
        let converted = file(source);
        for name in ["Display", "Error"] {
            assert_eq!(
                implementation(&plain, name),
                implementation(&converted, name)
            );
        }
    }
}

#[test]
fn source_free_error_requires_only_the_owners_normal_error_prerequisites() {
    let generated = file("#[error(\"rejected\")] struct Failure<T: ?Sized>(#[from(no_source)] T);");
    let error = implementation(&generated, "Error");
    let expected: syn::WhereClause =
        ::syn::parse_quote!(where Self: ::core::fmt::Debug + ::core::fmt::Display);
    assert_eq!(error.generics.where_clause, Some(expected));
    assert_eq!(error.generics.params, ::syn::parse_quote!(T: ?Sized));
    let output = error.to_token_stream().to_string();
    assert!(output.contains("Option :: None"));
    assert!(!output.contains("__ErgonomicsAsDynError"));
    assert!(!output.contains(":: Deref"));
}

#[test]
fn conversion_keeps_authored_generics_without_formatting_or_source_bounds() {
    let generated = file("#[error(\"rejected\")] struct Failure<'a, T: ?Sized, const N: usize>(#[from(no_source)] &'a T) where T: Source<N>;");
    let conversion = implementation(&generated, "From");
    assert_eq!(
        conversion.generics.params,
        ::syn::parse_quote!('a, T: ?Sized, const N: usize)
    );
    let expected: syn::WhereClause = ::syn::parse_quote!(
        where T: Source<N>, Self: ::core::marker::Sized, &'a T: ::core::marker::Sized
    );
    assert_eq!(conversion.generics.where_clause, Some(expected));
}

#[test]
fn payload_formatting_remains_an_independent_requirement() {
    let generated =
        file("#[error(\"rejected: {value}\")] struct Failure<T> { #[from(no_source)] value: T }");
    let display = implementation(&generated, "Display")
        .to_token_stream()
        .to_string();
    assert!(display.contains("T : :: core :: fmt :: Display"));
    let conversion = implementation(&generated, "From")
        .to_token_stream()
        .to_string();
    assert!(!conversion.contains(":: Debug"));
    assert!(!conversion.contains(":: Display"));
    assert!(!conversion.contains(":: Error"));
}

#[test]
fn mixed_variants_only_expose_selected_causal_fields() {
    let output = expand_source("enum Failure<T> { #[error(\"input\")] Input(#[from(no_source)] Payload<T>), #[error(\"cause\")] Cause(#[from] Cause) }")
        .unwrap().to_string();
    let no_source_arm = quote!(Self::Input(..) => ::core::option::Option::None).to_string();
    assert!(output.contains(&no_source_arm));
    assert!(output.contains("Cause : __ErgonomicsAsDynError"));
    assert!(!output.contains("Payload < T > : __ErgonomicsAsDynError"));
    assert!(output.contains(":: core :: convert :: From < Payload < T > >"));
    assert!(output.contains(":: core :: convert :: From < Cause >"));
}

#[test]
fn a_field_named_source_does_not_override_conversion_only_policy() {
    let generated =
        file("#[error(\"rejected\")] struct Failure<T> { #[from(no_source)] source: T }");
    let error = implementation(&generated, "Error")
        .to_token_stream()
        .to_string();
    assert!(error.contains("Self { .. } => :: core :: option :: Option :: None"));
    assert!(!error.contains("__ErgonomicsAsDynError"));
    let conversion = implementation(&generated, "From")
        .to_token_stream()
        .to_string();
    assert!(conversion.contains("Self { source : __ergonomics_error_value0 }"));
}

#[test]
fn recursive_payloads_gain_no_causal_helpers_or_recursive_error_bounds() {
    let generated = file("enum Failure { #[error(\"leaf\")] Leaf, #[error(\"stored\")] Stored(#[from(no_source)] Box<Self>) }");
    let error = implementation(&generated, "Error")
        .to_token_stream()
        .to_string();
    assert!(!error.contains("Box < Self >"));
    assert!(!error.contains("__ErgonomicsAsDynError"));
    assert_eq!(error.matches("Option :: None").count(), 2);
}

#[test]
fn conversion_names_still_avoid_raw_fields_and_authored_generic_names() {
    let generated = file("#[error(\"rejected\")] struct Failure<__ergonomics_error_value0> { #[from(no_source)] r#type: __ergonomics_error_value0 }");
    let conversion = implementation(&generated, "From")
        .to_token_stream()
        .to_string();
    assert!(conversion.contains("fn from (__ergonomics_error_value1 : __ergonomics_error_value0)"));
    assert!(conversion.contains("Self { r#type : __ergonomics_error_value1 }"));
}

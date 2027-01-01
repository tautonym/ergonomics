use super::*;

fn expand_source(source: &str) -> syn::Result<TokenStream> {
    expand(syn::parse_str(source).expect("parse derive input"))
}

fn error(source: &str) -> String {
    expand_source(source)
        .expect_err("expected rejected input")
        .to_string()
}

#[path = "error_tests/conversion_errors.rs"]
mod conversion_errors;
#[path = "error_tests/conversions.rs"]
mod conversions;

#[test]
fn explicit_and_inferred_from_sources_parse_on_all_shapes() {
    for source in [
        "#[error(\"failed\")] struct Failure;",
        "#[error(\"failed\")] struct Failure();",
        "#[error(\"failed\")] struct Failure {}",
        "#[error(\"failed: {0}\")] struct Failure(#[source] Cause);",
        "#[error(\"failed: {cause}\")] struct Failure { #[source] cause: Cause }",
        "#[error(transparent)] struct Failure(#[from] Cause);",
        "#[error(transparent)] struct Failure { #[from] cause: Cause }",
        "enum Failure { #[error(\"failure\")] Leaf, #[error(\"failed: {0}\")] Cause(#[from] Cause) }",
        "enum Failure {}",
    ] {
        let expanded = expand_source(source).expect("valid Error input");
        syn::parse2::<syn::File>(expanded).expect("valid generated Rust items");
    }
}

#[test]
fn a_field_named_source_has_no_implicit_causal_role() {
    let expanded =
        expand_source("#[error(\"failed: {source}\")] struct Failure { source: String }")
            .unwrap()
            .to_string();
    assert!(!expanded.contains("__ErgonomicsAsDynError"));
    assert!(expanded.contains("Option :: None"));
}

#[test]
fn direct_and_deref_causes_have_exact_target_bounds() {
    let direct = expand_source("#[error(\"failed\")] struct Failure<T> { #[source] cause: T }")
        .unwrap()
        .to_string();
    assert!(direct.contains("T : __ErgonomicsAsDynError"));
    let deref =
        expand_source("#[error(\"failed\")] struct Failure<T> { #[source(deref)] cause: T }")
            .unwrap()
            .to_string();
    assert!(deref.contains("T : :: core :: ops :: Deref"));
    assert!(deref.contains("< T as :: core :: ops :: Deref > :: Target : __ErgonomicsAsDynError"));
}

#[test]
fn transparent_error_forwards_without_static_inner_bound() {
    let expanded =
        expand_source("#[error(transparent)] struct Failure<'a, T>(#[source(deref)] &'a T);")
            .unwrap()
            .to_string();
    assert!(!expanded.contains("__ErgonomicsAsDynError"));
    assert!(expanded.contains(":: core :: error :: Error > :: source"));
    assert!(!expanded.contains(":: Target : 'static"));
}

#[test]
fn from_conversions_have_only_original_and_move_bounds() {
    let expanded =
        expand_source("#[error(transparent)] struct Failure<T: ?Sized>(#[from] T);").unwrap();
    let file = syn::parse2::<syn::File>(expanded).unwrap();
    let implementation = file.items.last().unwrap().to_token_stream().to_string();
    assert!(implementation.contains(":: core :: convert :: From < T >"));
    assert!(implementation.contains("T : :: core :: marker :: Sized"));
    assert!(!implementation.contains(":: Debug"));
    assert!(!implementation.contains(":: Display"));
    assert!(!implementation.contains(":: Error"));
}

#[test]
fn generated_names_do_not_capture_input_parameters() {
    let expanded = expand_source(
        "#[error(\"failed\")] struct Failure<__ErgonomicsAsDynError0, const __ergonomics_error_source0: usize> { #[source] cause: __ErgonomicsAsDynError0 }",
    )
    .unwrap()
    .to_string();
    assert!(expanded.contains("trait __ErgonomicsAsDynError1"));
    assert!(expanded.contains("cause : __ergonomics_error_source1"));
    let expanded = expand_source(
        "#[error(transparent)] struct Failure<T, const __ergonomics_error_value0: usize>(#[from] T);",
    )
    .unwrap()
    .to_string();
    assert!(expanded.contains("fn from (__ergonomics_error_value1 : T)"));
}

#[test]
fn recursive_causes_do_not_introduce_recursive_error_predicates() {
    let expanded = expand_source(
        "enum Failure { #[error(\"leaf\")] Leaf, #[error(\"next: {0}\")] Next(#[source(deref)] Box<Self>) }",
    )
    .unwrap()
    .to_string();
    assert!(expanded.contains("< Box < Self > as :: core :: ops :: Deref > :: Target : 'static"));
    assert!(!expanded.contains(":: Target : __ErgonomicsAsDynError"));
}

#[test]
fn associated_types_are_not_confused_with_owner_names() {
    let input: DeriveInput = ::syn::parse_quote!(
        struct Failure<T>(T::Failure);
    );
    assert!(!contains_owner(&::syn::parse_quote!(T::Failure), &input));
    assert!(!contains_owner(
        &::syn::parse_quote!(<T as Trait>::Failure),
        &input
    ));
    assert!(!contains_owner(
        &::syn::parse_quote!(<Self as Trait<T>>::Cause),
        &input
    ));
    assert!(!contains_owner(
        &::syn::parse_quote!(other::Failure<T>),
        &input
    ));
    assert!(contains_owner(&::syn::parse_quote!(Box<Self>), &input));
    assert!(contains_owner(
        &::syn::parse_quote!(Box<Failure<T>>),
        &input
    ));
}

#[test]
fn projected_and_other_module_causes_keep_their_bounds() {
    let expanded = expand_source(
        "#[error(\"failed\")] struct Failure<T> { #[source] cause: other::Failure<T> }",
    )
    .unwrap()
    .to_string();
    assert!(expanded.contains("other :: Failure < T > : __ErgonomicsAsDynError"));
    let expanded = expand_source(
        "#[error(\"failed\")] struct Failure<T> where Self: Source<T> { #[source] cause: <Self as Source<T>>::Cause }",
    )
    .unwrap()
    .to_string();
    assert!(expanded.contains("< Self as Source < T > > :: Cause : __ErgonomicsAsDynError"));
}

#[test]
fn rejects_misplaced_and_duplicate_source_helpers() {
    for source in [
        "#[source] #[error(\"failed\")] struct Failure;",
        "enum Failure { #[source] #[error(\"failed\")] Leaf }",
        "#[error(\"failed\")] struct Failure<#[from] T>(T);",
    ] {
        assert!(error(source).contains("individual error fields"));
    }
    assert!(
        error("#[error(\"failed\")] struct Failure(#[source] #[source] Cause);")
            .contains("use one #[source] attribute")
    );
    assert!(
        error("#[error(\"failed\")] struct Failure(#[from] #[from] Cause);")
            .contains("use one #[from] attribute")
    );
}

#[test]
fn rejects_multiple_sources_and_ambiguous_conversions() {
    assert!(
        error("#[error(\"failed\")] struct Failure(#[source] Cause, #[source] Other);")
            .contains("only one source field")
    );
    assert!(
        error("#[error(\"failed\")] struct Failure(#[from] Cause, u8);")
            .contains("requires exactly one field")
    );
    assert!(error(
        "enum Failure { #[error(\"first\")] First(#[from] Cause), #[error(\"second\")] Second(#[from] Cause) }"
    )
    .contains("duplicate #[from] source type"));
}

#[test]
fn rejects_malformed_source_and_conversion_options() {
    for source in [
        "#[error(\"failed\")] struct Failure(#[source()] Cause);",
        "#[error(\"failed\")] struct Failure(#[source = true] Cause);",
    ] {
        assert!(error(source).contains("expected #[source] or #[source(deref)]"));
    }
    assert!(
        error("#[error(\"failed\")] struct Failure(#[source(optional)] Cause);")
            .contains("unknown source option")
    );
    assert!(
        error("#[error(\"failed\")] struct Failure(#[source(deref, deref)] Cause);")
            .contains("duplicate source `deref`")
    );
    assert!(
        error("#[error(\"failed\")] struct Failure(#[source(deref = true)] Cause);")
            .contains("does not take a value")
    );
    assert!(
        error("#[error(\"failed\")] struct Failure(#[from()] Cause);")
            .contains("expected #[from] without arguments")
    );
}

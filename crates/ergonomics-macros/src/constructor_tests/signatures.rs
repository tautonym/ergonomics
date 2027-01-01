use super::*;

#[test]
fn requires_one_marker() {
    assert!(error(quote!(impl Limit { fn new() -> Self { Self } })).contains("mark exactly one"));
}

#[test]
fn accepts_impl_generics_and_method_where_clause() {
    let output = expand(
        TokenStream::new(),
        quote!(
            impl<'a, T: ?Sized, const N: usize> crate::model::Limit<&'a T, N>
            where
                T: 'a,
            {
                #[builder]
                fn new(value: &'a T, array: [u8; N]) -> Self
                where
                    Self: Sized,
                {
                    todo!()
                }
            }
        ),
    )
    .unwrap();
    syn::parse2::<syn::File>(output).unwrap();
}

#[test]
fn accepts_method_generic_parameters() {
    let generated = expand(
        TokenStream::new(),
        quote!(impl Limit {
            #[builder]
            fn new<T>(value: T) -> Self { todo!() }
        }),
    )
    .unwrap();
    syn::parse2::<syn::File>(generated).unwrap();
}

#[test]
fn rejects_non_constructor_result_shape() {
    assert!(error(quote!(impl Limit {
        #[builder] fn new() -> (usize, usize) { (0, 0) }
    }))
    .contains("Self or Result<Self, E>"));
}

#[test]
fn rejects_elided_borrows() {
    assert!(error(quote!(impl Limit {
        #[builder] fn new(name: &str) -> Self { todo!() }
    }))
    .contains("inputs require explicit named lifetimes"));
}

#[test]
fn rejects_ambiguous_markers() {
    assert!(error(quote!(impl Limit {
        #[builder] fn new() -> Self { Self }
        #[builder] fn other() -> Self { Self }
    }))
    .contains("mark exactly one"));
}

#[test]
fn parses_fallible_constructor_expansion() {
    let tokens = expand(
        TokenStream::new(),
        quote!(impl Limit {
            #[builder]
            pub fn new(#[builder(default = 10)] amount: usize) -> Result<Self, String> {
                todo!()
            }
        }),
    )
    .unwrap();
    syn::parse2::<syn::File>(tokens).unwrap();
}

#[test]
fn accepts_concrete_qualified_and_specialized_owner_returns() {
    for source in [
        "impl<T> crate::model::Store<Vec<T>> { #[builder] fn new(values: Vec<T>) -> crate::model::Store<Vec<T>> { todo!() } }",
        "impl<const N: usize> model::Store<[u8; N]> { #[builder] fn new(values: [u8; N]) -> Result<model::Store<[u8; N]>, Error> { todo!() } }",
        "impl<'a> Plain { #[builder] fn new(value: &'a str) -> Self { todo!() } }",
        "impl<T> Store<T> { #[builder] fn new(value: T) -> Store::<T> { todo!() } }",
        "impl r#type { #[builder] fn new() -> Self { todo!() } }",
    ] {
        let output = expand(TokenStream::new(), source.parse().unwrap()).unwrap();
        syn::parse2::<syn::File>(output).unwrap();
    }
}

#[test]
fn owner_return_matching_keeps_qualifications_and_arguments() {
    let owner: Type = parse_quote!(crate::model::Store<Vec<T>>);
    for supported in [
        "Self",
        "crate::model::Store<Vec<T>>",
        "crate::model::Store::<Vec::<T>>",
    ] {
        assert!(is_target(&syn::parse_str(supported).unwrap(), &owner));
    }
    for unsupported in [
        "Store<Vec<T>>",
        "other::Store<Vec<T>>",
        "crate::model::Store<T>",
        "crate::model::Store<Vec<u8>>",
        "Result<crate::model::Store<T>, E>",
        "Result<Self>",
        "Option<Self>",
        "&Self",
    ] {
        assert!(!is_target(&syn::parse_str(unsupported).unwrap(), &owner));
    }
}

#[test]
fn stored_and_output_lifetimes_have_focused_diagnostics() {
    for (source, expected) in [
        (
            "impl Store<'_> { #[builder] fn new() -> Self { todo!() } }",
            "owners require explicit named lifetimes",
        ),
        (
            "impl Store<&str> { #[builder] fn new() -> Self { todo!() } }",
            "owners require explicit named lifetimes",
        ),
        (
            "impl Store { #[builder] fn new(input: Cow<'_, str>) -> Self { todo!() } }",
            "inputs require explicit named lifetimes",
        ),
        (
            "impl Store { #[builder] fn new(input: Option<&'_ str>) -> Self { todo!() } }",
            "inputs require explicit named lifetimes",
        ),
        (
            "impl Store { #[builder] fn new(input: &'static str) -> Result<Self, &str> { todo!() } }",
            "outputs require explicit named lifetimes",
        ),
        (
            "impl<'a> Store<'a> { #[builder] fn new(input: &'a str) -> Store<'_> { todo!() } }",
            "outputs require explicit named lifetimes",
        ),
    ] {
        assert!(error(source.parse().unwrap()).contains(expected));
    }
}

#[test]
fn callable_types_keep_their_local_elision_scopes() {
    for source in [
        "impl Store { #[builder] fn new(callback: fn(&str) -> &str) -> Self { todo!() } }",
        "impl Store { #[builder] fn new(callback: Box<dyn Fn(&str) -> usize>) -> Self { todo!() } }",
        "impl<'a> Store<'a> { #[builder] fn new(callback: &'a dyn FnMut(&str)) -> Self { todo!() } }",
        "impl Store { #[builder] fn new() -> Result<Self, impl FnOnce(&str)> { todo!() } }",
        "impl Store<fn(&str) -> &str> { #[builder] fn new() -> Self { todo!() } }",
    ] {
        let output = expand(TokenStream::new(), source.parse().unwrap()).unwrap();
        syn::parse2::<syn::File>(output).unwrap();
    }
}

#[test]
fn unsupported_type_forms_have_focused_diagnostics() {
    for (source, expected) in [
        (
            "impl Store<_> { #[builder] fn new() -> Self { todo!() } }",
            "require explicit types",
        ),
        (
            "impl Store { #[builder] fn new(input: Vec<_>) -> Self { todo!() } }",
            "require explicit types",
        ),
        (
            "impl Store { #[builder] fn new(input: field_type!()) -> Self { todo!() } }",
            "do not support type macros",
        ),
        (
            "impl Store { #[builder] fn new() -> Result<Self, impl Debug + use<>> { todo!() } }",
            "do not yet support precise-capture",
        ),
        (
            "impl Store { #[builder] fn new(#[builder(default = size_of!(Self))] size: usize) -> Self { todo!() } }",
            "cannot rewrite Self inside macro input",
        ),
    ] {
        assert!(error(source.parse().unwrap()).contains(expected));
    }
}

#[test]
fn generic_names_cannot_hide_the_generated_builder_type() {
    for source in [
        "impl<StoreBuilder> Store<StoreBuilder> { #[builder] fn new() -> Self { todo!() } }",
        "impl<const StoreBuilder: usize> Store<StoreBuilder> { #[builder] fn new() -> Self { todo!() } }",
    ] {
        assert!(error(source.parse().unwrap()).contains("conflicts with the generated builder type"));
    }
}

#[test]
fn conditional_annotations_have_an_explicit_boundary() {
    for source in [
        "#[cfg(feature = \"value\")] impl Store { #[builder] fn new() -> Self { todo!() } }",
        "impl<#[cfg(feature = \"value\")] T> Store<T> { #[builder] fn new() -> Self { todo!() } }",
        "impl Store { #[builder] #[cfg(feature = \"value\")] fn new() -> Self { todo!() } }",
        "impl Store { #[builder] fn new(#[cfg(feature = \"value\")] value: u8) -> Self { todo!() } }",
    ] {
        assert!(error(source.parse().unwrap()).contains("conditional attributes"));
    }
}

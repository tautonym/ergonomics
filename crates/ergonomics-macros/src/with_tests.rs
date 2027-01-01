use super::expand;
use proc_macro2::TokenStream;
use quote::quote;

#[path = "with_tests/checked_emission.rs"]
mod checked_emission;
#[path = "with_tests/checked_options.rs"]
mod checked_options;
#[path = "with_tests/checked_support.rs"]
mod checked_support;
#[path = "with_tests/owner_emission.rs"]
mod owner_emission;
#[path = "with_tests/owner_options.rs"]
mod owner_options;

fn rejects(input: TokenStream, expected: &str) {
    let input = syn::parse2(input).expect("valid Rust declaration");
    let error = expand(input).expect_err("unsupported request must be rejected");
    assert!(error.to_string().contains(expected), "{error}");
}

#[test]
fn unknown_options_are_not_ignored() {
    rejects(
        quote!(
            struct Options {
                #[with(clone)]
                value: String,
            }
        ),
        "unknown With option",
    );
}

#[test]
fn duplicate_method_names_are_reported_before_emission() {
    rejects(
        quote! {
            struct Options {
                #[with] first: u8,
                #[with(name = with_first)] second: u8,
            }
        },
        "would generate `with_first` more than once",
    );
}

#[test]
fn const_does_not_hide_a_trait_conversion() {
    rejects(
        quote!(
            struct Options {
                #[with(const_fn, into)]
                value: u8,
            }
        ),
        "`const_fn` cannot be combined with `into`",
    );
}

#[test]
fn aliases_are_not_assumed_to_be_options() {
    rejects(
        quote!(
            struct Options {
                #[with(some)]
                value: Maybe<String>,
            }
        ),
        "type aliases are not resolved",
    );
}

#[test]
fn conditional_selected_fields_have_an_explicit_boundary() {
    rejects(
        quote! {
            struct Options {
                #[cfg(feature = "extra")]
                #[with]
                value: u8,
            }
        },
        "conditional attributes on selected fields",
    );
}

#[test]
fn packed_with_alignment_is_rejected() {
    rejects(
        quote!(
            #[repr(C, packed(2))]
            struct Options {
                #[with]
                value: u8,
            }
        ),
        "does not support #[repr(packed)]",
    );
}

#[test]
fn fields_without_selection_generate_no_methods() {
    let input = syn::parse2(quote!(
        struct Options {
            value: u8,
        }
    ))
    .unwrap();
    assert!(expand(input).unwrap().is_empty());
}

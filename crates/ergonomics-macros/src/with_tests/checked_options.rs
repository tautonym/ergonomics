use super::rejects;
use quote::quote;

#[test]
fn validator_and_error_are_required_together() {
    for attribute in [
        quote!(#[with(validate = check)]),
        quote!(#[with(error = E)]),
    ] {
        rejects(
            quote!(struct Config { #attribute limit: u8 }),
            "With requires `validate = path` and `error = ErrorType` together",
        );
    }
}

#[test]
fn repeated_checked_options_are_rejected() {
    for (attribute, expected) in [
        (
            quote!(#[with(validate = check, validate = other, error = E)]),
            "duplicate `validate` option",
        ),
        (
            quote!(#[with(validate = check, error = E, error = F)]),
            "duplicate `error` option",
        ),
    ] {
        rejects(quote!(struct Config { #attribute limit: u8 }), expected);
    }
}

#[test]
fn checked_methods_reject_const_validation() {
    rejects(
        quote!(
            struct Config {
                #[with(const_fn, validate = check, error = E)]
                limit: u8,
            }
        ),
        "`const_fn` cannot be combined with `validate`",
    );
}

#[test]
fn existing_const_conversion_diagnostic_keeps_precedence() {
    rejects(
        quote!(
            struct Config {
                #[with(const_fn, into, validate = check, error = E)]
                limit: u8,
            }
        ),
        "`const_fn` cannot be combined with `into`",
    );
}

#[test]
fn callbacks_require_attribute_free_paths() {
    for expression in [
        quote!(check()),
        quote!(|value| check(value)),
        quote!("check"),
        quote!((check)),
        quote!(
            #[allow(dead_code)]
            check
        ),
    ] {
        rejects(
            quote!(
                struct Config {
                    #[with(validate = #expression, error = E)]
                    limit: u8,
                }
            ),
            "With validator requires an attribute-free function path",
        );
    }
}

#[test]
fn generic_helpers_are_not_silently_ignored() {
    for parameter in [
        quote!(
            #[with(validate = check, error = E)]
            T
        ),
        quote!(#[with(validate = check, error = E)] 'a),
        quote!(#[with(validate = check, error = E)] const N: usize),
    ] {
        rejects(
            quote!(struct Config<#parameter> { limit: u8 }),
            "put #[with] on each field",
        );
    }
}

#[test]
fn checked_fields_share_the_existing_selection_and_collision_rules() {
    rejects(
        quote!(
            struct Config {
                #[with(validate = check, error = E)]
                #[with]
                limit: u8,
            }
        ),
        "use one #[with(...)] attribute per selected field",
    );
    rejects(
        quote!(
            struct Config {
                #[with]
                limit: u8,
                #[with(name = with_limit, validate = check, error = E)]
                other: u8,
            }
        ),
        "With would generate `with_limit` more than once",
    );
}

#[test]
fn checked_some_retains_the_option_syntax_boundary() {
    rejects(
        quote!(
            struct Config {
                #[with(some, validate = check, error = E)]
                limit: Maybe<u8>,
            }
        ),
        "type aliases are not resolved",
    );
}

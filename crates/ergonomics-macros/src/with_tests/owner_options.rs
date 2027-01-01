use super::rejects;

#[test]
fn owner_validation_requires_an_explicit_error_type() {
    rejects(
        ::quote::quote!(
            struct Config {
                #[with(validate_with_owner = Self::check)]
                limit: u8,
            }
        ),
        "With requires `validate_with_owner = path` and `error = ErrorType` together",
    );
}

#[test]
fn repeated_owner_validation_options_are_rejected() {
    for (attribute, expected) in [
        (
            ::quote::quote!(#[with(validate_with_owner = check, validate_with_owner = other, error = E)]),
            "duplicate `validate_with_owner` option",
        ),
        (
            ::quote::quote!(#[with(validate_with_owner = check, error = E, error = F)]),
            "duplicate `error` option",
        ),
    ] {
        rejects(
            ::quote::quote!(struct Config { #attribute limit: u8 }),
            expected,
        );
    }
}

#[test]
fn validation_selectors_are_mutually_exclusive_in_either_order() {
    for attribute in [
        ::quote::quote!(#[with(validate = value, validate_with_owner = owner, error = E)]),
        ::quote::quote!(#[with(validate_with_owner = owner, validate = value, error = E)]),
    ] {
        rejects(
            ::quote::quote!(struct Config { #attribute limit: u8 }),
            "With accepts only one of `validate` or `validate_with_owner`",
        );
    }
}

#[test]
fn owner_validators_require_attribute_free_paths() {
    for expression in [
        ::quote::quote!(check()),
        ::quote::quote!(|owner, value| check(owner, value)),
        ::quote::quote!("check"),
        ::quote::quote!((check)),
        ::quote::quote!(
            #[allow(dead_code)]
            check
        ),
    ] {
        rejects(
            ::quote::quote!(
                struct Config {
                    #[with(validate_with_owner = #expression, error = E)]
                    limit: u8,
                }
            ),
            "With validator requires an attribute-free function path",
        );
    }
}

#[test]
fn owner_validation_rejects_const_methods() {
    rejects(
        ::quote::quote!(
            struct Config {
                #[with(const_fn, validate_with_owner = check, error = E)]
                limit: u8,
            }
        ),
        "`const_fn` cannot be combined with `validate_with_owner`",
    );
}

#[test]
fn const_conversion_diagnostic_still_has_precedence() {
    rejects(
        ::quote::quote!(
            struct Config {
                #[with(const_fn, into, validate_with_owner = check, error = E)]
                limit: u8,
            }
        ),
        "`const_fn` cannot be combined with `into`",
    );
}

#[test]
fn owner_validation_has_no_implicit_flag_or_short_alias() {
    for attribute in [
        ::quote::quote!(#[with(owner, validate = check, error = E)]),
        ::quote::quote!(#[with(validate_with = check, error = E)]),
    ] {
        rejects(
            ::quote::quote!(struct Config { #attribute limit: u8 }),
            "unknown With option",
        );
    }
}

#[test]
fn owner_methods_keep_existing_selection_and_collision_rules() {
    rejects(
        ::quote::quote!(
            struct Config {
                #[with(validate_with_owner = check, error = E)]
                #[with]
                limit: u8,
            }
        ),
        "use one #[with(...)] attribute per selected field",
    );
    rejects(
        ::quote::quote!(
            struct Config {
                #[with]
                limit: u8,
                #[with(name = with_limit, validate_with_owner = check, error = E)]
                other: u8,
            }
        ),
        "With would generate `with_limit` more than once",
    );
}

#[test]
fn owner_some_keeps_the_existing_option_syntax_boundary() {
    rejects(
        ::quote::quote!(
            struct Config {
                #[with(some, validate_with_owner = check, error = E)]
                limit: Maybe<u8>,
            }
        ),
        "type aliases are not resolved",
    );
}

#[test]
fn owner_helpers_remain_field_only() {
    rejects(
        ::quote::quote!(
            #[with(validate_with_owner = check, error = E)]
            struct Config {
                limit: u8,
            }
        ),
        "put #[with] on each field",
    );
    rejects(
        ::quote::quote!(
            struct Config<#[with(validate_with_owner = check, error = E)] T> {
                limit: T,
            }
        ),
        "put #[with] on each field",
    );
}

#[test]
fn owner_selection_does_not_bypass_raw_conditional_guards() {
    rejects(
        ::quote::quote!(
            struct Config {
                #[cfg(feature = "extra")]
                #[with(validate_with_owner = check, error = E)]
                limit: u8,
            }
        ),
        "conditional attributes on selected fields",
    );
}

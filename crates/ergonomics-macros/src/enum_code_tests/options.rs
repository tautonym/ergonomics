use super::{generated, quote, rejects, traits};

#[test]
fn canonical_codes_are_explicit_on_every_variant() {
    rejects(
        quote!(
            enum State {
                #[code("ready")]
                Ready,
                Closed,
            }
        ),
        "each EnumCode variant requires #[code(\"canonical\")]",
    );
}

#[test]
fn variant_markers_require_a_literal_first() {
    for marker in [
        quote!(#[code]),
        quote!(#[code()]),
        quote!(#[code = "ready"]),
        quote!(#[code(alias = "ready")]),
        quote!(#[code(42)]),
        quote!(#[code(concat!("rea", "dy"))]),
    ] {
        rejects(
            quote!(enum State { #marker Ready }),
            "EnumCode variants require a canonical string literal first",
        );
    }
}

#[test]
fn variant_options_only_select_explicit_aliases() {
    for marker in [
        quote!(#[code("ready", rename = "new")]),
        quote!(#[code("ready", display)]),
        quote!(#[code("ready", "another")]),
    ] {
        rejects(
            quote!(enum State { #marker Ready }),
            "unknown EnumCode variant option",
        );
    }
}

#[test]
fn aliases_require_literal_strings() {
    for value in [
        quote!(12),
        quote!(false),
        quote!(PATH),
        quote!(concat!("a", "b")),
    ] {
        rejects(
            quote!(
                enum State {
                    #[code("ready", alias = #value)]
                    Ready,
                }
            ),
            "EnumCode aliases must be string literals",
        );
    }
}

#[test]
fn empty_codes_and_aliases_are_rejected() {
    rejects(
        quote!(
            enum State {
                #[code("")]
                Ready,
            }
        ),
        "EnumCode canonical code must not be empty",
    );
    rejects(
        quote!(
            enum State {
                #[code("ready", alias = "")]
                Ready,
            }
        ),
        "EnumCode alias must not be empty",
    );
}

#[test]
fn exactly_one_marker_is_allowed_at_each_scope() {
    rejects(
        quote! {
            #[code(display)] #[code(from_str)]
            enum State { #[code("ready")] Ready }
        },
        "use one #[code(...)] attribute on the enum",
    );
    rejects(
        quote!(
            enum State {
                #[code("ready")]
                #[code("READY")]
                Ready,
            }
        ),
        "use one #[code(...)] attribute per variant",
    );
}

#[test]
fn container_marker_must_select_known_operations() {
    for marker in [
        quote!(#[code]),
        quote!(#[code()]),
        quote!(#[code = "ready"]),
    ] {
        rejects(
            quote!(#marker enum State { #[code("ready")] Ready }),
            "EnumCode container options must select",
        );
    }
    rejects(
        quote!(
            #[code(case_insensitive)]
            enum State {
                #[code("ready")]
                Ready,
            }
        ),
        "unknown EnumCode option",
    );
}

#[test]
fn repeated_flags_are_rejected() {
    for flag in [quote!(display), quote!(from_str)] {
        rejects(
            quote!(
                #[code(#flag, #flag)]
                enum State {
                    #[code("ready")]
                    Ready,
                }
            ),
            "duplicate EnumCode option",
        );
    }
}

#[test]
fn flags_do_not_accept_values_or_arguments() {
    for option in [
        quote!(display = true),
        quote!(from_str = parse),
        quote!(display(true)),
        quote!(from_str()),
    ] {
        rejects(
            quote!(
                #[code(#option)]
                enum State {
                    #[code("ready")]
                    Ready,
                }
            ),
            "EnumCode options are flags and take no value",
        );
    }
}

#[test]
fn standard_traits_are_selected_independently() {
    for (marker, expected) in [
        (quote!(), vec![]),
        (quote!(#[code(display)]), vec!["Display"]),
        (
            quote!(#[code(from_str)]),
            vec!["Debug", "Display", "Error", "FromStr"],
        ),
        (
            quote!(#[code(display, from_str,)]),
            vec!["Display", "Debug", "Display", "Error", "FromStr"],
        ),
    ] {
        let file = generated(quote!(#marker enum State { #[code("ready",)] Ready }));
        assert_eq!(traits(&file), expected);
    }
}

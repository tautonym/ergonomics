use super::{generated, quote, rejects};

#[test]
fn only_nonempty_enums_are_supported() {
    for input in [
        quote!(
            struct State;
        ),
        quote!(union State { value: u8 }),
    ] {
        rejects(input, "EnumCode supports enums");
    }
    rejects(
        quote!(
            enum State {}
        ),
        "EnumCode requires at least one unit variant",
    );
}

#[test]
fn tuple_named_and_empty_payload_shapes_are_rejected() {
    for variant in [
        quote!(Ready(u8)),
        quote!(Ready { value: u8 }),
        quote!(Ready()),
        quote!(Ready {}),
    ] {
        rejects(
            quote!(enum State { #[code("ready")] #variant }),
            "EnumCode supports only unit variants",
        );
    }
}

#[test]
fn helper_attributes_on_fields_and_generic_parameters_are_not_ignored() {
    rejects(
        quote!(
            enum State {
                #[code("ready")]
                Ready(#[code("value")] u8),
            }
        ),
        "put #[code(...)] on the enum or unit variants, not on fields",
    );
    rejects(
        quote!(
            enum State<#[code] const N: usize> {
                #[code("ready")]
                Ready,
            }
        ),
        "put #[code(...)] on the enum or unit variants, not on generic parameters",
    );
}

#[test]
fn every_input_string_has_a_unique_meaning() {
    for variants in [
        quote!(
            #[code("ready")]
            Ready,
            #[code("ready")]
            Closed
        ),
        quote!(
            #[code("ready", alias = "open")]
            Ready,
            #[code("open")]
            Closed
        ),
        quote!(
            #[code("ready")]
            Ready,
            #[code("closed", alias = "ready")]
            Closed
        ),
        quote!(
            #[code("ready", alias = "open")]
            Ready,
            #[code("closed", alias = "open")]
            Closed
        ),
        quote!(
            #[code("ready", alias = "ready")]
            Ready
        ),
        quote!(
            #[code("ready", alias = "open", alias = "open")]
            Ready
        ),
        quote!(
            #[code("a", alias = "\u{61}")]
            Ready
        ),
    ] {
        rejects(
            quote!(enum State { #variants }),
            "duplicate EnumCode string",
        );
    }
}

#[test]
fn exact_distinct_unicode_case_and_whitespace_remain_distinct() {
    generated(quote! {
        enum State {
            #[code("a", alias = "A", alias = " a", alias = "a ")]
            A,
            #[code("é", alias = "e\u{301}")]
            Unicode,
            #[code("\0", alias = " ")]
            Control,
        }
    });
}

#[test]
fn remaining_conditionals_are_rejected_at_all_relevant_scopes() {
    for input in [
        quote!(
            #[cfg(active)]
            enum State {
                #[code("ready")]
                Ready,
            }
        ),
        quote!(
            enum State {
                #[cfg(active)]
                #[code("ready")]
                Ready,
            }
        ),
        quote!(
            enum State {
                #[cfg_attr(active, code("ready"))]
                Ready,
            }
        ),
        quote!(
            enum State<#[cfg(active)] const N: usize> {
                #[code("ready")]
                Ready,
            }
        ),
    ] {
        rejects(
            input,
            "EnumCode does not support remaining conditional attributes",
        );
    }
}

#[test]
fn variants_cannot_take_generated_associated_names() {
    for name in [
        quote!(as_str),
        quote!(parse_code),
        quote!(CODES),
        quote!(r#as_str),
    ] {
        rejects(
            quote!(enum State { #[code("ready")] #name }),
            "EnumCode variant name conflicts with generated associated item",
        );
    }
}

#[test]
fn type_parameters_cannot_shadow_type_names_used_by_output() {
    rejects(
        quote!(
            enum State<State> {
                #[code("ready")]
                Ready,
            }
        ),
        "EnumCode type parameters cannot shadow the enum or its error companion",
    );
    rejects(
        quote!(
            #[code(from_str)]
            enum State<StateParseError> {
                #[code("ready")]
                Ready,
            }
        ),
        "EnumCode type parameters cannot shadow the enum or its error companion",
    );
}

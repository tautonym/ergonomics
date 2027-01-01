use super::{quote, rejects};

#[test]
fn only_named_structs_are_supported() {
    for input in [
        quote!(
            struct Options;
        ),
        quote!(
            struct Options(u8);
        ),
        quote!(
            enum Options {
                One,
            }
        ),
        quote!(union Options { number: u8 }),
    ] {
        rejects(input, "supports structs with named fields");
    }
}

#[test]
fn an_empty_selection_has_a_focused_error() {
    rejects(
        quote!(
            struct Options {
                value: u8,
            }
        ),
        "at least one field selected with #[patch]",
    );
}

#[test]
fn every_fixed_entrypoint_is_reserved() {
    for name in ["new", "default", "is_empty", "apply", "try_apply"] {
        let name = syn::parse_str::<syn::Ident>(name).unwrap();
        rejects(
            quote! {
                struct Options { #[patch(name = #name)] value: u8 }
            },
            "reserved or requested more than once",
        );
    }
}

#[test]
fn optional_setter_collisions_are_detected_before_emission() {
    rejects(
        quote! {
            struct Options {
                #[patch] value: Option<u8>,
                #[patch] maybe_value: bool,
            }
        },
        "`maybe_value` is reserved or requested more than once",
    );
    rejects(
        quote! {
            struct Options {
                #[patch(name = label)] first: Option<u8>,
                #[patch(name = clear_label)] second: bool,
            }
        },
        "`clear_label` is reserved or requested more than once",
    );
}

#[test]
fn conditional_selected_fields_are_not_reinterpreted() {
    for attribute in [
        quote!(#[cfg(feature = "x")]),
        quote!(#[cfg_attr(feature = "x", doc = "x")]),
    ] {
        rejects(
            quote! {
                struct Options { #attribute #[patch] value: u8 }
            },
            "remaining conditional attributes on selected fields",
        );
    }
}

#[test]
fn conditional_generic_parameters_are_not_reinterpreted() {
    rejects(
        quote! {
            struct Options<#[cfg(feature = "x")] T> { #[patch] value: T }
        },
        "generic parameters accept only documentation and standard lint attributes",
    );
}

#[test]
fn packed_structs_cannot_require_unaligned_swaps() {
    for attribute in [quote!(#[repr(packed)]), quote!(#[repr(C, packed(2))])] {
        rejects(
            quote! {
                #attribute
                struct Options { #[patch] value: u8 }
            },
            "does not support #[repr(packed)]",
        );
    }
}

#[test]
fn type_parameters_cannot_shadow_the_owner_or_generated_companions() {
    for name in ["Options", "OptionsPatch", "OptionsPatchError"] {
        let name = syn::parse_str::<syn::Ident>(name).unwrap();
        rejects(
            quote! {
                struct Options<#name> { #[patch] value: #name }
            },
            "must not be shadowed by type parameters",
        );
    }
}

#[test]
fn opaque_relocated_macros_are_rejected_even_without_visible_self_tokens() {
    rejects(
        quote! {
            struct Options { #[patch] value: field_type!() }
        },
        "cannot relocate opaque macro input",
    );
    rejects(
        quote! {
            #[patch(validate = check, error = error_type!())]
            struct Options { #[patch] value: u8 }
        },
        "cannot relocate opaque macro input",
    );
    rejects(
        quote! {
            struct Options<const N: usize = { length!() }> { #[patch] value: [u8; N] }
        },
        "cannot relocate opaque macro input",
    );
}

#[test]
fn inferred_relocated_types_are_not_guessed() {
    rejects(
        quote! {
            struct Options { #[patch] value: _ }
        },
        "requires explicit field, error, and generic types",
    );
}

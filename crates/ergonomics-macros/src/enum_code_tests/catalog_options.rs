use super::{generated, inherent, quote, rejects, traits, ToTokens};

#[test]
fn catalog_and_standard_traits_are_independently_selected() {
    for (marker, expected) in [
        (quote!(#[code(catalog)]), vec![]),
        (quote!(#[code(catalog, display)]), vec!["Display"]),
        (
            quote!(#[code(catalog, from_str)]),
            vec!["Debug", "Display", "Error", "FromStr"],
        ),
        (
            quote!(#[code(catalog, display, from_str,)]),
            vec!["Display", "Debug", "Display", "Error", "FromStr"],
        ),
    ] {
        let file = generated(quote!(#marker enum Mode { #[code("ready",)] Ready }));
        assert_eq!(traits(&file), expected);
        assert_eq!(inherent(&file).items.len(), 7);
    }
    let ordered = generated(quote! {
        #[code(display, catalog, from_str)] enum Mode { #[code("ready")] Ready }
    });
    let reordered = generated(quote! {
        #[code(from_str, catalog, display)] enum Mode { #[code("ready")] Ready }
    });
    assert_eq!(
        ordered.to_token_stream().to_string(),
        reordered.to_token_stream().to_string()
    );
}

#[test]
fn catalog_flag_rejects_repetition_values_and_arguments() {
    rejects(
        quote! { #[code(catalog, catalog)] enum Mode { #[code("ready")] Ready } },
        "duplicate EnumCode option",
    );
    for option in [
        quote!(catalog = true),
        quote!(catalog = false),
        quote!(catalog()),
        quote!(catalog(all)),
    ] {
        rejects(
            quote! { #[code(#option)] enum Mode { #[code("ready")] Ready } },
            "EnumCode options are flags and take no value",
        );
    }
    rejects(
        quote! { #[code(catalog)] #[code(display)] enum Mode { #[code("ready")] Ready } },
        "use one #[code(...)] attribute on the enum",
    );
}

#[test]
fn catalog_flag_is_not_a_variant_field_or_generic_parameter_policy() {
    for marker in [quote!(#[code(catalog)]), quote!(#[code("ready", catalog)])] {
        let message = if marker.to_string().contains("ready") {
            "unknown EnumCode variant option"
        } else {
            "EnumCode variants require a canonical string literal first"
        };
        rejects(
            quote! { #[code(catalog)] enum Mode { #marker Ready } },
            message,
        );
    }
    rejects(
        quote! {
            #[code(catalog)] enum Mode { #[code("ready")] Ready(#[code(catalog)] u8) }
        },
        "put #[code(...)] on the enum or unit variants, not on fields",
    );
    rejects(
        quote! {
            #[code(catalog)] enum Mode<#[code(catalog)] const N: usize> { #[code("ready")] Ready }
        },
        "put #[code(...)] on the enum or unit variants, not on generic parameters",
    );
}

#[test]
fn catalog_reserves_its_associated_names_only_when_selected() {
    for name in [
        quote!(ALL),
        quote!(COUNT),
        quote!(index),
        quote!(from_index),
        quote!(r#index),
    ] {
        let unselected = generated(quote! { enum Mode { #[code("ready")] #name } });
        assert_eq!(inherent(&unselected).items.len(), 3);
        rejects(
            quote! { #[code(catalog)] enum Mode { #[code("ready")] #name } },
            "EnumCode variant name conflicts with generated associated item",
        );
    }
}

#[test]
fn catalog_keeps_nonempty_unit_shape_and_explicit_code_requirements() {
    rejects(
        quote! { #[code(catalog)] enum Mode {} },
        "EnumCode requires at least one unit variant",
    );
    for variant in [
        quote!(Ready()),
        quote!(Ready {}),
        quote!(Ready(u8)),
        quote!(Ready { value: u8 }),
    ] {
        rejects(
            quote! { #[code(catalog)] enum Mode { #[code("ready")] #variant } },
            "EnumCode supports only unit variants; payloads need an explicit parser",
        );
    }
    rejects(
        quote! { #[code(catalog)] enum Mode { Ready } },
        "each EnumCode variant requires #[code(\"canonical\")]",
    );
}

#[test]
fn container_diagnostics_preserve_the_legacy_full_fragments() {
    for marker in [
        quote!(#[code]),
        quote!(#[code()]),
        quote!(#[code = "ready"]),
    ] {
        rejects(
            quote! { #marker enum Mode { #[code("ready")] Ready } },
            "EnumCode container options must select `display` or `from_str`",
        );
    }
    rejects(
        quote! { #[code(unknown)] enum Mode { #[code("ready")] Ready } },
        "unknown EnumCode option; expected `display` or `from_str`",
    );
}

#[test]
fn catalog_does_not_accept_unresolved_conditional_shapes() {
    for input in [
        quote! { #[code(catalog)] #[cfg(active)] enum Mode { #[code("ready")] Ready } },
        quote! { #[code(catalog)] enum Mode { #[cfg(active)] #[code("ready")] Ready } },
        quote! { #[code(catalog)] enum Mode<#[cfg(active)] const N: usize> { #[code("ready")] Ready } },
    ] {
        rejects(
            input,
            "EnumCode does not support remaining conditional attributes",
        );
    }
}

use super::{generated, methods, quote, rejects};

#[test]
fn unknown_container_options_are_rejected() {
    rejects(
        quote! {
            #[patch(validate_all)]
            struct Options { #[patch] value: u8 }
        },
        "unknown Patch option",
    );
}

#[test]
fn configured_validation_requires_an_explicit_error_partner() {
    for attribute in [
        quote!(#[patch(validate = check)]),
        quote!(#[patch(error = Error)]),
    ] {
        rejects(
            quote! {
                #attribute
                struct Options { #[patch] value: u8 }
            },
            "requires `validate = path` and `error = ErrorType` together",
        );
    }
}

#[test]
fn unknown_field_options_are_rejected() {
    rejects(
        quote! {
            struct Options { #[patch(clone)] value: u8 }
        },
        "unknown Patch field option",
    );
}

#[test]
fn duplicate_configuration_is_never_silently_overwritten() {
    for attribute in [
        quote!(#[patch(name = A, name = B)]),
        quote!(#[patch(validate = first, validate = second, error = Error)]),
        quote!(#[patch(validate = check, error = A, error = B)]),
    ] {
        rejects(
            quote! {
                #attribute
                struct Options { #[patch] value: u8 }
            },
            "duplicate Patch",
        );
    }
    for field in [
        quote!(#[patch(name = a, name = b)]),
        quote!(#[patch(into, into)]),
    ] {
        rejects(
            quote! {
                struct Options { #field value: u8 }
            },
            "duplicate Patch field",
        );
    }
}

#[test]
fn repeated_selection_attributes_are_rejected() {
    rejects(
        quote! {
            #[patch(name = A)]
            #[patch(name = B)]
            struct Options { #[patch] value: u8 }
        },
        "use one #[patch(...)] attribute",
    );
    rejects(
        quote! {
            struct Options { #[patch] #[patch] value: u8 }
        },
        "use one #[patch(...)] attribute",
    );
}

#[test]
fn into_is_only_a_flag() {
    for attribute in [quote!(#[patch(into = true)]), quote!(#[patch(into(u8))])] {
        rejects(
            quote! {
                struct Options { #attribute value: u8 }
            },
            "flag and takes no value",
        );
    }
}

#[test]
fn selected_aliases_have_only_the_exact_replacement_method() {
    let file = generated(quote! {
        struct Options { #[patch] value: OptionalAlias<String> }
    });
    let names = methods(&file, "OptionsPatch")
        .iter()
        .map(|method| method.sig.ident.to_string())
        .collect::<Vec<_>>();
    assert_eq!(names, ["new", "is_empty", "value", "apply"]);
}

#[test]
fn renamed_optional_setters_share_one_name_stem() {
    let file = generated(quote! {
        #[patch(name = Update)]
        struct Options { #[patch(name = r#type)] value: core::option::Option<String> }
    });
    let names = methods(&file, "Update")
        .iter()
        .map(|method| method.sig.ident.to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        [
            "new",
            "is_empty",
            "r#type",
            "maybe_type",
            "clear_type",
            "apply"
        ]
    );
}

use super::{generated, methods, quote, rejects};

#[test]
fn lookup_requires_one_nested_error_type() {
    for (selection, diagnostic) in [
        (quote!(lookup), "lookup(error = ErrorType)"),
        (quote!(lookup = Error), "lookup(error = ErrorType)"),
        (quote!(lookup()), "requires an explicit `error = ErrorType`"),
        (
            quote!(lookup(source = Error)),
            "unknown Patch lookup option",
        ),
        (
            quote!(lookup(error = First, error = Second)),
            "duplicate Patch lookup `error` option",
        ),
        (
            quote!(lookup(error = First), lookup(error = Second)),
            "duplicate Patch `lookup` option",
        ),
    ] {
        rejects(
            quote! {
                #[patch(#selection)]
                struct Options { #[patch(key = "A", parse = read)] value: u8 }
            },
            diagnostic,
        );
    }
}

#[test]
fn mapping_requires_both_key_and_parser() {
    for selection in [quote!(key = "A"), quote!(parse = read)] {
        rejects(
            quote! {
                #[patch(lookup(error = Error))]
                struct Options { #[patch(#selection)] value: u8 }
            },
            "require `key = \"...\"` and `parse = path` together",
        );
    }
}

#[test]
fn duplicate_field_mapping_options_are_rejected() {
    for (selection, diagnostic) in [
        (
            quote!(key = "A", key = "B", parse = read),
            "duplicate Patch field `key` option",
        ),
        (
            quote!(key = "A", parse = first, parse = second),
            "duplicate Patch field `parse` option",
        ),
    ] {
        rejects(
            quote! {
                #[patch(lookup(error = Error))]
                struct Options { #[patch(#selection)] value: u8 }
            },
            diagnostic,
        );
    }
}

#[test]
fn a_mapping_needs_its_explicit_container_error_policy() {
    rejects(
        quote! {
            struct Options { #[patch(key = "A", parse = read)] value: u8 }
        },
        "require #[patch(lookup(error = ErrorType))] on the owner",
    );
    rejects(
        quote! {
            #[patch(lookup(error = Error))]
            struct Options { #[patch] value: u8 }
        },
        "lookup needs at least one field",
    );
}

#[test]
fn empty_keys_are_rejected_without_imposing_environment_naming_rules() {
    rejects(
        quote! {
            #[patch(lookup(error = Error))]
            struct Options { #[patch(key = "", parse = read)] value: u8 }
        },
        "lookup keys must not be empty",
    );
    generated(quote! {
        #[patch(lookup(error = Error))]
        struct Options {
            #[patch(key = "worker.batch", parse = read)] first: u8,
            #[patch(key = " worker=batch\0", parse = read)] second: u8,
            #[patch(key = "Σ", parse = read)] third: u8,
        }
    });
}

#[test]
fn key_uniqueness_compares_decoded_literals_exactly() {
    rejects(
        quote! {
            #[patch(lookup(error = Error))]
            struct Options {
                #[patch(key = "A", parse = read)] first: u8,
                #[patch(key = "\u{41}", parse = read)] second: u8,
            }
        },
        "lookup keys must be unique",
    );
    generated(quote! {
        #[patch(lookup(error = Error))]
        struct Options {
            #[patch(key = "A", parse = read)] upper: u8,
            #[patch(key = "a", parse = read)] lower: u8,
        }
    });
}

#[test]
fn lookup_entry_name_is_reserved_only_when_selected() {
    let file = generated(quote! {
        struct Options { #[patch] try_from_lookup: u8 }
    });
    let setter = methods(&file, "OptionsPatch")
        .into_iter()
        .find(|method| method.sig.ident == "try_from_lookup")
        .unwrap();
    assert!(setter.sig.receiver().is_some());
    rejects(
        quote! {
            #[patch(lookup(error = Error))]
            struct Options {
                #[patch(key = "A", parse = read)] try_from_lookup: u8,
            }
        },
        "`try_from_lookup` is reserved or requested more than once",
    );
}

#[test]
fn lookup_and_application_errors_are_independent() {
    let file = generated(quote! {
        #[patch(name = Update, lookup(error = ReadError), validate = check, error = ApplyError)]
        struct Options { #[patch(key = "A", parse = read)] value: u8 }
    });
    let names = methods(&file, "Update")
        .iter()
        .map(|method| method.sig.ident.to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        ["new", "is_empty", "value", "try_apply", "try_from_lookup"]
    );
    rejects(
        quote! {
            #[patch(lookup(error = ReadError), error = ApplyError)]
            struct Options { #[patch(key = "A", parse = read)] value: u8 }
        },
        "requires `validate = path` and `error = ErrorType` together",
    );
}

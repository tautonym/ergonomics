use super::*;

#[test]
fn rejects_missing_container_selection() {
    rejects(
        quote!(
            struct Name(String);
        ),
        "add #[validated(validate(check)",
    );
}

#[test]
fn rejects_bare_and_name_value_container_attributes() {
    for attribute in [quote!(#[validated]), quote!(#[validated = "check"])] {
        rejects(
            quote!(#attribute struct Name(String);),
            "expected #[validated(...)]",
        );
    }
}

#[test]
fn rejects_repeated_container_attributes() {
    rejects(
        quote!(
            #[validated(validate(check), error = E)]
            #[validated(into)]
            struct Name(String);
        ),
        "use one #[validated(...)] attribute",
    );
}

#[test]
fn requires_both_validation_and_its_error_type() {
    rejects(
        quote!(
            #[validated(error = E)]
            struct Name(String);
        ),
        "requires validate(check)",
    );
    rejects(
        quote!(
            #[validated(validate(check))]
            struct Name(String);
        ),
        "requires error = Type",
    );
}

#[test]
fn rejects_empty_function_lists() {
    rejects(
        quote!(
            #[validated(normalize(), validate(check), error = E)]
            struct Name(String);
        ),
        "normalize requires at least one function",
    );
    rejects(
        quote!(
            #[validated(validate(), error = E)]
            struct Name(String);
        ),
        "validate requires at least one function",
    );
}

#[test]
fn requires_parenthesized_function_lists() {
    for option in [quote!(normalize = trim), quote!(validate = check)] {
        rejects(
            quote!(
                #[validated(#option, error = E)]
                struct Name(String);
            ),
            "requires a parenthesized function list",
        );
    }
}

#[test]
fn rejects_function_expressions_and_closures() {
    for expression in [
        quote!(|value| value),
        quote!(make_validator()),
        quote!({ check }),
    ] {
        rejects(
            quote!(
                #[validated(validate(#expression), error = E)]
                struct Name(String);
            ),
            "requires function paths, not expressions",
        );
    }
}

#[test]
fn rejects_duplicate_top_level_options() {
    for options in [
        quote!(
            normalize(trim),
            normalize(lower),
            validate(check),
            error = E
        ),
        quote!(validate(check), validate(other), error = E),
        quote!(validate(check), error = E, error = F),
        quote!(validate(check), error = E, into, into),
    ] {
        rejects(
            quote!(
                #[validated(#options)]
                struct Name(String);
            ),
            "duplicate validated",
        );
    }
}

#[test]
fn rejects_unknown_options_and_values_on_into() {
    rejects(
        quote!(
            #[validated(validate(check), error = E, from)]
            struct Name(String);
        ),
        "unknown validated option",
    );
    for option in [quote!(into = true), quote!(into(String))] {
        rejects(
            quote!(
                #[validated(validate(check), error = E, #option)]
                struct Name(String);
            ),
            "`into` does not take a value",
        );
    }
}

#[test]
fn accepts_qualified_paths_and_trailing_commas() {
    let file = generated(quote! {
        #[validated(
            normalize(<Policy as Normalize>::apply, Self::trim,),
            validate(<Policy as Validate>::check, checks::bounded::<32>,),
            error = Failure,
        )]
        struct Name(String);
    });
    assert_eq!(constructor(&file).sig.ident, "new");
}

#[test]
fn repeated_function_paths_are_explicit_repeated_calls() {
    let file = generated(quote! {
        #[validated(normalize(step, step), validate(check, check), error = E)]
        struct Name(String);
    });
    let body = constructor(&file).block.to_token_stream().to_string();
    assert_eq!(body.matches("(step)").count(), 2);
    assert_eq!(body.matches("(check)").count(), 2);
}

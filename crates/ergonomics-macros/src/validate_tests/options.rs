use super::*;

#[test]
fn requires_an_error_and_at_least_one_check() {
    rejects(
        quote!(
            struct Record;
        ),
        "add #[validate(error = ErrorType)]",
    );
    rejects(
        quote!(
            #[validate(check(test))]
            struct Record;
        ),
        "requires error = Type",
    );
    rejects(
        quote!(
            #[validate(error = E)]
            struct Record;
        ),
        "needs at least one",
    );
}

#[test]
fn explicit_method_names_and_visibility_override_the_defaults() {
    let file = generated(quote! {
        #[validate(error = E, check(check), name = r#type, vis = pub(crate))]
        pub struct Record;
    });
    assert_eq!(method(&file).sig.ident.to_string(), "r#type");
    assert_eq!(
        method(&file).vis.to_token_stream().to_string(),
        "pub (crate)"
    );
    let file = generated(quote! {
        #[validate(error = E, check(check), vis = pub(self))]
        pub struct Record;
    });
    assert_eq!(
        method(&file).vis.to_token_stream().to_string(),
        "pub (self)"
    );
}

#[test]
fn private_owner_keeps_a_private_default_method() {
    let file = generated(quote! {
        #[validate(error = E, check(check))] struct Record;
    });
    assert!(matches!(method(&file).vis, syn::Visibility::Inherited));
}

#[test]
fn trailing_commas_are_allowed_in_all_selected_lists() {
    generated(quote! {
        #[validate(error = E, check(record,),)]
        struct Record { #[validate(field,)] value: u8 }
    });
}

#[test]
fn rejects_duplicate_container_and_field_attributes() {
    rejects(
        quote! {
            #[validate(error = E)] #[validate(check(check))] struct Record;
        },
        "use one #[validate(...)] attribute",
    );
    rejects(
        quote! {
            #[validate(error = E)]
            struct Record { #[validate(first)] #[validate(second)] value: u8 }
        },
        "use one #[validate(...)] attribute",
    );
}

#[test]
fn rejects_each_duplicate_container_option() {
    for option in [
        quote!(error = E, error = E),
        quote!(check(first), check(second)),
        quote!(name = first, name = second),
        quote!(vis = pub, vis = pub(crate)),
    ] {
        rejects(
            quote!(
                #[validate(#option)]
                struct Record;
            ),
            "duplicate Validate",
        );
    }
}

#[test]
fn rejects_unknown_options_and_non_list_attributes() {
    rejects(
        quote!(
            #[validate(error = E, skip)]
            struct Record;
        ),
        "unknown Validate option",
    );
    rejects(
        quote!(
            #[validate]
            struct Record;
        ),
        "expected #[validate(error",
    );
    rejects(
        quote!(
            #[validate = "check"]
            struct Record;
        ),
        "expected #[validate(error",
    );
    rejects(
        quote!(
            #[validate(error = E)]
            struct Record(#[validate] u8);
        ),
        "expected #[validate(path",
    );
    rejects(
        quote!(
            #[validate(error = E)]
            struct Record(#[validate = "check"] u8);
        ),
        "expected #[validate(path",
    );
}

#[test]
fn rejects_empty_callback_lists_and_missing_parentheses() {
    rejects(
        quote!(
            #[validate(error = E, check())]
            struct Record;
        ),
        "check requires at least one",
    );
    rejects(
        quote!(
            #[validate(error = E, check = rule)]
            struct Record;
        ),
        "check requires a parenthesized",
    );
    rejects(
        quote!(
            #[validate(error = E)]
            struct Record(#[validate()] u8);
        ),
        "field selection requires at least one",
    );
}

#[test]
fn rejects_callback_expressions_in_both_positions() {
    for callback in [
        quote!("check"),
        quote!(check()),
        quote!(|_| Ok(())),
        quote!((check)),
    ] {
        rejects(
            quote!(
                #[validate(error = E, check(#callback))]
                struct Record;
            ),
            "require function paths",
        );
        rejects(
            quote!(
                #[validate(error = E)]
                struct Record(#[validate(#callback)] u8);
            ),
            "require function paths",
        );
    }
}

#[test]
fn rejects_empty_or_quoted_visibility() {
    rejects(
        quote!(
            #[validate(error = E, check(check), vis =)]
            struct Record;
        ),
        "vis requires native Rust visibility",
    );
    rejects(
        quote!(
            #[validate(error = E, check(check), vis = "pub")]
            struct Record;
        ),
        "vis requires native Rust visibility",
    );
}

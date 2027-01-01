use super::*;

#[test]
fn closures_and_paths_keep_their_own_call_contracts() {
    let file = generated(quote! {
        #[validate(error = Failure, check(Self::record))]
        struct Record {
            #[validate(predicate = |value| !value.is_empty(), error = self.failure())]
            text: String,
            #[validate(error = Failure, predicate = Self::accepted::<T>,)]
            value: T,
        }
    });
    let output = method(&file).to_token_stream().to_string();
    assert!(
        output.contains("FnOnce (& __ErgonomicsValidationValue) -> :: core :: primitive :: bool")
    );
    assert!(output.contains(":: < String , _ > (& self . text , | value | ! value . is_empty ())"));
    assert!(output.contains("(Self :: accepted :: < T >) (& self . value)"));
    assert!(output.contains("Err (self . failure ())"));
    assert!(output.find("self . failure ()") < output.find("(Self :: record) (self)"));
    assert!(!output.contains("From"));
}

#[test]
fn missing_and_repeated_predicate_options_are_diagnosed() {
    for (options, message) in [
        (quote!(predicate = check), "requires error = value"),
        (quote!(error = E), "requires predicate = rule"),
        (
            quote!(predicate = check, predicate = check, error = E),
            "duplicate Validate field `predicate`",
        ),
        (
            quote!(predicate = check, error = E, error = E),
            "duplicate Validate field `error`",
        ),
        (
            quote!(predicate = check, error = E, message = "bad"),
            "unknown Validate field option",
        ),
    ] {
        rejects(
            quote!(
                #[validate(error = E)]
                struct Record(#[validate(#options)] u8);
            ),
            message,
        );
    }
}

#[test]
fn predicate_options_do_not_merge_with_a_callback_sequence() {
    for options in [
        quote!(first, predicate = check, error = E),
        quote!(predicate = check, error = E, last),
    ] {
        rejects(
            quote!(
                #[validate(error = E)]
                struct Record(#[validate(#options)] u8);
            ),
            "cannot be combined with callback lists",
        );
    }
}

#[test]
fn predicate_values_require_a_closure_or_function_path() {
    for condition in [
        quote!(true),
        quote!("check"),
        quote!(check()),
        quote!({ check }),
    ] {
        rejects(
            quote! {
                #[validate(error = E)]
                struct Record(#[validate(predicate = #condition, error = E)] u8);
            },
            "predicate requires a closure or function path",
        );
    }
}

#[test]
fn callbacks_named_predicate_and_error_are_still_ordinary_paths() {
    let file = generated(quote! {
        #[validate(error = E)]
        struct Record(#[validate(predicate, error)] u8);
    });
    let output = method(&file).to_token_stream().to_string();
    assert!(output.contains("(predicate) (& self . 0)"));
    assert!(output.contains("(error) (& self . 0)"));
}

#[test]
fn predicate_helper_names_avoid_authored_generic_names() {
    let file = generated(quote! {
        #[validate(error = ())]
        struct Record<__ErgonomicsValidationValue> {
            #[validate(predicate = |_| true, error = ())]
            value: __ErgonomicsValidationValue,
        }
    });
    let output = method(&file).to_token_stream().to_string();
    assert!(output.contains("__ErgonomicsValidationValue_0"));
}

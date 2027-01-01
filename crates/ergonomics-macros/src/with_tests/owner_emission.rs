use super::checked_support::{generated, implementation, method};
use ::quote::ToTokens;

#[test]
fn each_validation_selector_generates_its_explicit_call_shape() {
    let file = generated(::quote::quote!(
        pub(crate) struct Config {
            #[with]
            ordinary: u8,
            #[with(validate = check, error = E)]
            value: u8,
            #[with(validate_with_owner = Self::check_owner, error = E)]
            owner: u8,
            untouched: u8,
        }
    ));
    assert_eq!(implementation(&file).items.len(), 3);
    assert_eq!(
        method(&file, "with_ordinary")
            .sig
            .output
            .to_token_stream()
            .to_string(),
        "-> Self"
    );
    let value = method(&file, "with_value").to_token_stream().to_string();
    assert!(value.contains("match check (& __ergonomics_with_value)"));
    let owner = method(&file, "with_owner");
    assert_eq!(owner.vis.to_token_stream().to_string(), "pub (crate)");
    assert_eq!(
        owner.sig.output.to_token_stream().to_string(),
        "-> :: core :: result :: Result < Self , E >"
    );
    assert!(owner.sig.constness.is_none() && owner.sig.asyncness.is_none());
    assert!(owner
        .to_token_stream()
        .to_string()
        .contains("match Self :: check_owner (& self , & __ergonomics_with_value)"));
}

#[test]
fn conversion_precedes_owner_borrow_and_assignment_wraps_after_validation() {
    let file = generated(::quote::quote!(
        struct Config {
            #[with(some, into, validate_with_owner = check, error = E)]
            label: Option<String>,
        }
    ));
    let emitted = method(&file, "with_label").to_token_stream().to_string();
    assert!(emitted.contains("impl :: core :: convert :: Into < String >"));
    let conversion = emitted.find("Into :: into").unwrap();
    let validation = emitted
        .find("match check (& self , & __ergonomics_with_value)")
        .unwrap();
    let assignment = emitted.find("self . label =").unwrap();
    let wrapping = emitted.find(":: core :: option :: Option :: Some").unwrap();
    assert!(conversion < validation && validation < assignment && assignment < wrapping);
    assert_eq!(emitted.matches("Into :: into").count(), 1);
    assert_eq!(emitted.matches("match check (").count(), 1);
    assert_eq!(emitted.matches("self . label =").count(), 1);
    assert!(emitted.contains(":: core :: result :: Result :: Ok (())"));
    assert!(emitted.contains("return :: core :: result :: Result :: Err (__ergonomics_with_error)"));
    assert!(!emitted.contains('?'));
}

#[test]
fn owner_validation_can_borrow_the_complete_option_input() {
    let file = generated(::quote::quote!(
        struct Config {
            #[with(validate_with_owner = check, error = E)]
            label: Option<String>,
        }
    ));
    let emitted = method(&file, "with_label").to_token_stream().to_string();
    assert!(emitted.contains(": Option < String >"));
    assert!(emitted.contains("match check (& self , & __ergonomics_with_value)"));
    assert!(!emitted.contains("Option :: Some"));
}

#[test]
fn owner_paths_errors_and_where_bounds_keep_the_original_scope() {
    let file = generated(::quote::quote!(
        pub struct Config<'a, T: ?Sized + Policy, const N: usize>
        where
            T::Item: Sized,
        {
            #[with(validate_with_owner = <Self as Policy>::check::<N>, error = <Self as Policy>::Error)]
            value: &'a T::Item,
        }
    ));
    let implementation = implementation(&file);
    assert_eq!(implementation.generics.params.len(), 3);
    assert_eq!(
        implementation
            .generics
            .where_clause
            .as_ref()
            .unwrap()
            .predicates
            .len(),
        1
    );
    let emitted = implementation.to_token_stream().to_string();
    assert!(emitted.contains("T : ? Sized + Policy"));
    assert!(emitted
        .contains("< Self as Policy > :: check :: < N > (& self , & __ergonomics_with_value)"));
    assert!(emitted.contains("Result < Self , < Self as Policy > :: Error >"));
    assert!(!emitted.contains("Clone"));
    assert!(!emitted.contains("Debug"));
    assert!(!emitted.contains("From"));
    assert!(!emitted.contains("'static"));
}

#[test]
fn owner_callback_and_error_bindings_avoid_authored_identifiers() {
    let file = generated(::quote::quote!(
        struct Config<const __ergonomics_with_value: usize> {
            #[with(validate_with_owner = __ergonomics_with_value_0, error = E)]
            bytes: [u8; __ergonomics_with_value],
            marker: __ergonomics_with_error,
        }
    ));
    let emitted = method(&file, "with_bytes").to_token_stream().to_string();
    assert!(emitted.contains("__ergonomics_with_value_1 :"));
    assert!(
        emitted.contains("match __ergonomics_with_value_0 (& self , & __ergonomics_with_value_1)")
    );
    assert!(emitted.contains("Result :: Err (__ergonomics_with_error_0)"));
}

#[test]
fn owner_docs_and_custom_names_describe_the_same_consuming_boundary() {
    let file = generated(::quote::quote!(
        struct Config {
            #[doc = "The retry limit."]
            #[with(name = r#type, validate_with_owner = Self::check, error = &'static str)]
            limit: u8,
        }
    ));
    let emitted = method(&file, "r#type").to_token_stream().to_string();
    assert!(emitted.contains("The retry limit."));
    assert!(emitted.contains("Consumes `self` on success and failure"));
    assert!(
        emitted.contains("after conversion and before replacement; it sees the old field value")
    );
    assert!(emitted.contains("Result < Self , & 'static str >"));
    assert!(!emitted.contains("with_limit"));
}

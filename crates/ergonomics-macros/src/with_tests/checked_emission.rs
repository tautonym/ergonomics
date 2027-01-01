use super::checked_support::{generated, implementation, method};
use quote::{quote, ToTokens};

#[test]
fn only_selected_checked_fields_return_the_exact_result() {
    let file = generated(quote!(
        pub(crate) struct Config {
            #[with]
            ordinary: u8,
            #[with(validate = check, error = E)]
            checked: u8,
            untouched: u8,
        }
    ));
    assert_eq!(implementation(&file).items.len(), 2);
    let ordinary = method(&file, "with_ordinary");
    assert_eq!(ordinary.sig.output.to_token_stream().to_string(), "-> Self");
    let checked = method(&file, "with_checked");
    assert_eq!(checked.vis.to_token_stream().to_string(), "pub (crate)");
    assert_eq!(
        checked.sig.output.to_token_stream().to_string(),
        "-> :: core :: result :: Result < Self , E >",
    );
    assert!(checked.sig.constness.is_none());
    assert!(checked.sig.asyncness.is_none());
}

#[test]
fn conversion_validation_wrapping_and_assignment_have_a_fixed_order() {
    let file = generated(quote!(
        struct Config {
            #[with(some, into, validate = check, error = E)]
            label: Option<String>,
        }
    ));
    let emitted = method(&file, "with_label").to_token_stream().to_string();
    assert!(emitted.contains("impl :: core :: convert :: Into < String >"));
    let conversion = emitted.find("Into :: into").unwrap();
    let validation = emitted.find("match check (").unwrap();
    let assignment = emitted.find("self . label =").unwrap();
    let wrapping = emitted.find(":: core :: option :: Option :: Some").unwrap();
    assert!(conversion < validation && validation < assignment && assignment < wrapping);
    assert_eq!(emitted.matches("match check (").count(), 1);
    assert!(emitted.contains(":: core :: result :: Result :: Ok (())"));
    assert!(!emitted.contains('?'));
}

#[test]
fn whole_options_are_validated_without_implicit_some_projection() {
    let file = generated(quote!(
        struct Config {
            #[with(validate = check, error = E)]
            label: Option<String>,
        }
    ));
    let emitted = method(&file, "with_label").to_token_stream().to_string();
    assert!(emitted.contains(": Option < String >"));
    assert!(!emitted.contains("Option :: Some"));
}

#[test]
fn owner_scope_and_qualified_callbacks_are_preserved() {
    let file = generated(quote!(
        pub struct Config<'a, T: Policy, const N: usize>
        where
            T::Item: Sized,
        {
            #[with(validate = <Self as Policy>::check::<N>, error = <Self as Policy>::Error)]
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
    assert!(emitted.contains("< Self as Policy > :: check :: < N >"));
    assert!(emitted.contains("Result < Self , < Self as Policy > :: Error >"));
    assert!(!emitted.contains("Clone"));
    assert!(!emitted.contains("Debug"));
    assert!(!emitted.contains("From"));
}

#[test]
fn checked_binding_names_avoid_authored_identifiers() {
    let file = generated(quote!(
        struct Config<const __ergonomics_with_value: usize> {
            #[with(validate = __ergonomics_with_value_0, error = E)]
            #[doc = "the configured bytes"]
            bytes: [u8; __ergonomics_with_value],
            marker: __ergonomics_with_error,
        }
    ));
    let emitted = method(&file, "with_bytes").to_token_stream().to_string();
    assert!(emitted.contains("__ergonomics_with_value_1 :"));
    assert!(emitted.contains("match __ergonomics_with_value_0 (& __ergonomics_with_value_1)"));
    assert!(emitted.contains("Result :: Err (__ergonomics_with_error_0)"));
}

#[test]
fn checked_docs_and_custom_names_keep_the_authored_selection_visible() {
    let file = generated(quote!(
        struct Config {
            #[doc = "The retry limit."]
            #[with(name = r#type, validate = Self::check, error = &'static str)]
            limit: u8,
        }
    ));
    let checked = method(&file, "r#type");
    let emitted = checked.to_token_stream().to_string();
    assert!(emitted.contains("The retry limit."));
    assert!(emitted.contains("Consumes `self` on success and failure"));
    assert!(emitted.contains("Result < Self , & 'static str >"));
    assert!(!emitted.contains("with_limit"));
}

#[test]
fn checked_names_do_not_shadow_a_bare_value_validator() {
    let file = generated(quote!(
        struct Config {
            #[with(validate = value, error = E)]
            limit: u8,
        }
    ));
    let emitted = method(&file, "with_limit").to_token_stream().to_string();
    assert!(emitted.contains("match value (& __ergonomics_with_value)"));
    assert!(!emitted.contains("mut self , value : u8"));
}

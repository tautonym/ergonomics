use super::*;

#[test]
fn registration_looks_up_canonical_names_and_keeps_exact_topics() {
    let topic = Topic::new("Orders.Created").unwrap();
    let mut registry = ConsumerRegistry::new();
    assert!(registry.is_empty());
    registry.register(" \tBILLING\r\n", &topic).unwrap();
    assert_eq!(registry.len(), 1);
    assert!(!registry.is_empty());
    for name in ["billing", "BILLING", " billing "] {
        let actual = registry.topic(name).unwrap();
        assert!(core::ptr::eq(actual, &topic));
        assert_eq!(actual.as_ref(), "Orders.Created");
    }
}

#[test]
fn duplicate_canonical_names_never_replace_the_previous_topic() {
    let original = Topic::new("orders.created").unwrap();
    let replacement = Topic::new("orders.changed").unwrap();
    let mut registry = ConsumerRegistry::new();
    registry.register("billing", &original).unwrap();

    let error = registry.register("  BILLING  ", &replacement).unwrap_err();
    let RegistryError::DuplicateName { name } = error else {
        panic!("expected duplicate name");
    };
    assert_eq!(name.into_inner(), "billing");
    assert_eq!(registry.len(), 1);
    assert!(core::ptr::eq(registry.topic("billing").unwrap(), &original));
}

#[test]
fn repeating_the_same_name_and_topic_is_still_a_duplicate() {
    let topic = Topic::new("orders.created").unwrap();
    let mut registry = ConsumerRegistry::new();
    registry.register("billing", &topic).unwrap();
    assert!(matches!(
        registry.register("BILLING", &topic),
        Err(RegistryError::DuplicateName { .. })
    ));
    assert_eq!(registry.len(), 1);
}

#[test]
fn different_consumers_can_select_the_same_topic() {
    let topic = Topic::new("orders.created").unwrap();
    let mut registry = ConsumerRegistry::default();
    registry.register("billing", &topic).unwrap();
    registry.register("audit", &topic).unwrap();
    assert_eq!(registry.len(), 2);
    assert!(core::ptr::eq(
        registry.topic("BILLING").unwrap(),
        registry.topic(" AUDIT ").unwrap(),
    ));
}

#[test]
fn invalid_registration_preserves_registry_and_owned_rejection() {
    let topic = Topic::new("orders.created").unwrap();
    let mut registry = ConsumerRegistry::new();
    registry.register("billing", &topic).unwrap();
    let mut input = String::with_capacity(100);
    input.push_str("  AUDIT!  ");
    let pointer = input.as_ptr();
    let error = registry.register(input, &topic).unwrap_err();
    let RegistryError::InvalidName(rejection) = error else {
        panic!("expected checked-name rejection");
    };
    let (candidate, cause) = rejection.into_parts();
    assert_eq!(candidate, "audit!");
    assert_eq!(candidate.as_ptr(), pointer);
    assert_eq!(cause, NameError::UnsupportedByte { index: 5 });
    assert_eq!(registry.len(), 1);
    assert!(core::ptr::eq(registry.topic("billing").unwrap(), &topic));
}

#[test]
fn invalid_and_unknown_lookups_are_distinct_and_do_not_mutate() {
    let topic = Topic::new("orders.created").unwrap();
    let mut registry = ConsumerRegistry::new();
    registry.register("billing", &topic).unwrap();
    assert!(matches!(
        registry.topic("  "),
        Err(RegistryError::InvalidName(_))
    ));
    let RegistryError::UnknownName { name } = registry.topic(" AUDIT ").unwrap_err() else {
        panic!("expected unknown canonical name");
    };
    assert_eq!(name.into_inner(), "audit");
    assert_eq!(registry.len(), 1);
}

#[test]
fn lookup_borrow_can_outlive_the_registry_that_did_not_own_the_topic() {
    let topic = Topic::new("orders.created").unwrap();
    let found = {
        let mut registry = ConsumerRegistry::new();
        registry.register("billing", &topic).unwrap();
        registry.topic("billing").unwrap()
    };
    assert!(core::ptr::eq(found, &topic));
}

#[test]
fn registry_error_chain_preserves_rejection_and_rule_identity() {
    use std::error::Error;

    let registry = ConsumerRegistry::new();
    let error = registry.topic("SECRET!").unwrap_err();
    let rejection = error
        .source()
        .unwrap()
        .downcast_ref::<ConsumerNameRejection>()
        .unwrap();
    let RegistryError::InvalidName(stored) = &error else {
        panic!("expected invalid name");
    };
    assert!(core::ptr::eq(rejection, stored));
    let rule = rejection
        .source()
        .unwrap()
        .downcast_ref::<NameError>()
        .unwrap();
    assert!(core::ptr::eq(rule, rejection.error()));
    assert!(!error.to_string().contains("secret"));
}

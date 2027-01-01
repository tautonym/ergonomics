use crate::{configure, Limits, Plan, PlanError};

#[test]
fn omitted_inputs_use_exact_defaults_and_preserve_direct_constructor_behavior() {
    let built = Plan::builder().endpoint("local").capacity(64).build();
    let direct = Plan::new("local".to_owned(), 64, Limits::default(), None);
    assert_eq!(built, direct);
    let plan = built.unwrap();
    assert_eq!(plan.endpoint(), "local");
    assert_eq!(plan.capacity(), 64);
    assert_eq!(plan.limits().attempts(), 3);
    assert_eq!(plan.limits().batch_size(), 16);
    assert_eq!(plan.label(), &None);
    assert_eq!(plan.to_string(), "local: 64 queued");
}

#[test]
fn supplied_options_and_both_optional_routes_keep_conversion_and_ownership() {
    let named = Plan::builder()
        .capacity(48)
        .label("foreground")
        .endpoint("remote")
        .limits(Limits::new(5, 24))
        .build()
        .unwrap();
    let direct = Plan::new(
        "remote".to_owned(),
        48,
        Limits::new(5, 24),
        Some("foreground".to_owned()),
    );
    assert_eq!(Ok(named), direct);
    let absent = Plan::builder()
        .endpoint("remote")
        .capacity(16)
        .maybe_label(None)
        .build()
        .unwrap();
    assert_eq!(absent.label(), &None);
}

#[test]
fn checked_construction_keeps_error_values_and_validation_order() {
    let errors = [
        ("", 0, 0, 0, PlanError::EmptyEndpoint),
        ("local", 0, 0, 16, PlanError::ZeroLimit),
        (
            "local",
            7,
            2,
            8,
            PlanError::InsufficientCapacity {
                capacity: 7,
                minimum: 8,
            },
        ),
    ];
    for (endpoint, capacity, attempts, batch_size, expected) in errors {
        let built = Plan::builder()
            .endpoint(endpoint)
            .capacity(capacity)
            .limits(Limits::new(attempts, batch_size))
            .build();
        let direct = Plan::new(
            endpoint.to_owned(),
            capacity,
            Limits::new(attempts, batch_size),
            None,
        );
        assert_eq!(built, direct);
        let error = built.unwrap_err();
        assert_eq!(error, expected);
        assert!(std::error::Error::source(&error).is_none());
    }
    assert_eq!(
        PlanError::InsufficientCapacity {
            capacity: 7,
            minimum: 8,
        }
        .to_string(),
        "capacity 7 is below batch size 8"
    );
}

#[test]
fn the_ordinary_caller_uses_the_checked_builder_and_preserves_large_backlogs() {
    let plan = configure("local", 512).unwrap();
    assert_eq!(plan.capacity(), 512);
    assert_eq!(plan.label().as_deref(), Some("replication"));
    assert_eq!(configure("", 512), Err(PlanError::EmptyEndpoint));
}

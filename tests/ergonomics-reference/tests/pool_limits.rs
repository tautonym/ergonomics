use ergonomics_reference::pool_limits::{LimitsError, LimitsResult, PoolLimits};

#[test]
fn aliased_builder_and_positional_constructor_share_the_domain_contract() {
    for (maximum, minimum) in [(16, 4), (1, 1), (0, 0), (0, 1), (4, 5)] {
        let direct: LimitsResult<PoolLimits> = PoolLimits::new(maximum, minimum);
        let named: LimitsResult<PoolLimits> = PoolLimits::builder()
            .max_connections(maximum)
            .min_idle(minimum)
            .build();
        let values = |limits: PoolLimits| (limits.max_connections(), limits.min_idle());
        assert_eq!(named.map(values), direct.map(values));
    }
}

#[test]
fn aliased_default_path_preserves_success_and_first_error() {
    for maximum in [0, 1, 16] {
        let named: LimitsResult<PoolLimits> =
            PoolLimits::builder().max_connections(maximum).build();
        let direct: LimitsResult<PoolLimits> = PoolLimits::new(maximum, 0);
        let values = |limits: PoolLimits| (limits.max_connections(), limits.min_idle());
        assert_eq!(named.map(values), direct.map(values));
    }
}

#[test]
fn named_construction_uses_the_authored_optional_minimum() {
    let limits = PoolLimits::builder().max_connections(16).build().unwrap();
    assert_eq!(limits.min_idle(), 0);
    assert_eq!(limits.max_connections(), 16);
}

#[test]
fn construction_checks_both_bounds_with_explicit_error_precedence() {
    assert_eq!(PoolLimits::new(0, 4).unwrap_err(), LimitsError::ZeroMaximum);
    assert_eq!(
        PoolLimits::builder()
            .max_connections(4)
            .min_idle(5)
            .build()
            .unwrap_err(),
        LimitsError::MinimumExceedsMaximum {
            minimum: 5,
            maximum: 4,
        }
    );
}

#[test]
fn setters_accept_zero_minimum_and_equal_bounds() {
    let limits = PoolLimits::new(16, 4)
        .unwrap()
        .with_min_idle(0)
        .unwrap()
        .with_max_connections(1)
        .unwrap()
        .with_min_idle(1)
        .unwrap();
    assert_eq!((limits.min_idle(), limits.max_connections()), (1, 1));
}

#[test]
fn each_setter_checks_against_the_other_current_field() {
    let above = PoolLimits::new(16, 4).unwrap().with_min_idle(17);
    assert_eq!(
        above.unwrap_err(),
        LimitsError::MinimumExceedsMaximum {
            minimum: 17,
            maximum: 16,
        }
    );
    let below = PoolLimits::new(16, 4).unwrap().with_max_connections(3);
    assert_eq!(
        below.unwrap_err(),
        LimitsError::MinimumExceedsMaximum {
            minimum: 4,
            maximum: 3,
        }
    );
    assert_eq!(
        PoolLimits::new(16, 4)
            .unwrap()
            .with_max_connections(0)
            .unwrap_err(),
        LimitsError::ZeroMaximum
    );
}

#[test]
fn increasing_capacity_before_the_minimum_keeps_every_step_valid() {
    let limits = PoolLimits::new(16, 4)
        .unwrap()
        .with_max_connections(32)
        .unwrap()
        .with_min_idle(24)
        .unwrap();
    assert_eq!((limits.min_idle(), limits.max_connections()), (24, 32));
    assert_eq!(
        limits.with_max_connections(8).unwrap_err(),
        LimitsError::MinimumExceedsMaximum {
            minimum: 24,
            maximum: 8,
        }
    );
}

#[test]
fn lowering_the_minimum_permits_a_smaller_capacity() {
    let limits = PoolLimits::new(16, 4)
        .unwrap()
        .with_min_idle(1)
        .unwrap()
        .with_max_connections(2)
        .unwrap();
    assert_eq!((limits.min_idle(), limits.max_connections()), (1, 2));
}

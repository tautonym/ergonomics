//! Metrics and health checks expose selected borrowed components without registration.

/// One observable metric sample.
pub trait Metric {
    /// Return the current value.
    fn sample(&self) -> u64;
}

/// A simple metric with no cloning requirement.
pub struct Gauge(u64);

impl Metric for Gauge {
    fn sample(&self) -> u64 {
        self.0
    }
}

/// One declaration keeps collector membership and its count aligned.
#[derive(ergonomics::FieldGroup)]
#[group(name = collectors, item = &dyn Metric, count = COLLECTOR_COUNT)]
pub struct PoolMetrics {
    #[group(collectors)]
    size: Gauge,
    #[group(collectors)]
    idle: Gauge,
    #[group(collectors)]
    in_use: Gauge,
}

impl PoolMetrics {
    /// Construct three fixed-cardinality pool measurements.
    pub fn new(size: u64, idle: u64, in_use: u64) -> Self {
        Self {
            size: Gauge(size),
            idle: Gauge(idle),
            in_use: Gauge(in_use),
        }
    }
}

/// A component that can be inspected without taking ownership.
pub trait HealthCheck {
    /// The current state of the component.
    fn is_healthy(&self) -> bool;
}

struct BorrowedCheck<'a>(&'a bool);

impl HealthCheck for BorrowedCheck<'_> {
    fn is_healthy(&self) -> bool {
        *self.0
    }
}

/// Borrowed health checks use the same API as metric collectors.
#[derive(ergonomics::FieldGroup)]
#[group(name = checks, item = &dyn HealthCheck, count = CHECK_COUNT)]
pub struct ComponentChecks<'a> {
    #[group(checks)]
    storage: BorrowedCheck<'a>,
    #[group(checks)]
    queue: BorrowedCheck<'a>,
}

impl<'a> ComponentChecks<'a> {
    /// Retain borrowed state without requiring a static component registry.
    pub fn new(storage: &'a bool, queue: &'a bool) -> Self {
        Self {
            storage: BorrowedCheck(storage),
            queue: BorrowedCheck(queue),
        }
    }

    /// Inspect the group through normal iterator operations.
    pub fn is_ready(&self) -> bool {
        self.checks().into_iter().all(HealthCheck::is_healthy)
    }
}

//! Typed SQL outcomes with fixed-size counter storage and canonical labels.
//!
//! ```
//! use ergonomics_reference::metric_catalog::{AcquireOutcome, OperationOutcome, SqlMetrics};
//!
//! let mut metrics = SqlMetrics::default();
//! metrics.record_acquire(AcquireOutcome::Acquired);
//! metrics.record_operation(OperationOutcome::Timeout);
//! assert_eq!(metrics.acquire_count(&AcquireOutcome::Acquired), 1);
//! assert_eq!(metrics.operation_count(&OperationOutcome::Timeout), 1);
//! assert_eq!(metrics.operation_samples().last(), Some(("timeout", 1)));
//! ```

#[derive(ergonomics::EnumCode)]
#[code(catalog)]
pub enum AcquireOutcome {
    #[code("acquired", alias = "ready")]
    Acquired,
    #[code("timeout")]
    Timeout,
    #[code("closed")]
    Closed,
}

#[derive(ergonomics::EnumCode)]
#[code(catalog)]
pub enum OperationOutcome {
    #[code("committed", alias = "ok")]
    Committed,
    #[code("rejected")]
    Rejected,
    #[code("timeout")]
    Timeout,
}

#[derive(Debug, Default)]
pub struct SqlMetrics {
    acquisitions: [u64; AcquireOutcome::COUNT],
    operations: [u64; OperationOutcome::COUNT],
}

impl SqlMetrics {
    /// Records one acquisition outcome, saturating its counter at u64::MAX.
    pub fn record_acquire(&mut self, outcome: AcquireOutcome) {
        let count = &mut self.acquisitions[outcome.index()];
        *count = count.saturating_add(1);
    }

    /// Records one operation outcome, saturating its counter at u64::MAX.
    pub fn record_operation(&mut self, outcome: OperationOutcome) {
        let count = &mut self.operations[outcome.index()];
        *count = count.saturating_add(1);
    }

    pub fn acquire_count(&self, outcome: &AcquireOutcome) -> u64 {
        self.acquisitions[outcome.index()]
    }

    pub fn operation_count(&self, outcome: &OperationOutcome) -> u64 {
        self.operations[outcome.index()]
    }

    /// Emits canonical acquisition labels in declaration order, including zeros.
    pub fn acquire_samples(&self) -> impl ExactSizeIterator<Item = (&'static str, u64)> + '_ {
        AcquireOutcome::ALL
            .into_iter()
            .map(|outcome| (outcome.as_str(), self.acquire_count(&outcome)))
    }

    /// Emits canonical operation labels in declaration order, including zeros.
    pub fn operation_samples(&self) -> impl ExactSizeIterator<Item = (&'static str, u64)> + '_ {
        OperationOutcome::ALL
            .into_iter()
            .map(|outcome| (outcome.as_str(), self.operation_count(&outcome)))
    }
}

#[cfg(test)]
#[path = "metric_catalog_tests.rs"]
mod tests;

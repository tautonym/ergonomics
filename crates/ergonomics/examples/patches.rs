//! Stage related edits, validate them together, and recover a rejected request.

#[derive(Debug, ergonomics::Error)]
#[error("minimum workers {minimum} exceeds maximum {maximum}")]
struct InvalidRange {
    minimum: u16,
    maximum: u16,
}

#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = InvalidRange)]
struct WorkerLimits {
    #[patch]
    minimum: u16,
    #[patch]
    maximum: u16,
    #[patch(into)]
    label: Option<String>,
}

impl WorkerLimits {
    fn validate(&self) -> Result<(), InvalidRange> {
        if self.minimum <= self.maximum {
            Ok(())
        } else {
            Err(InvalidRange {
                minimum: self.minimum,
                maximum: self.maximum,
            })
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let original = WorkerLimits {
        minimum: 1,
        maximum: 4,
        label: Some("interactive".into()),
    };
    let rejected = WorkerLimitsPatch::new()
        .minimum(6)
        .try_apply(original)
        .err()
        .expect("this request exceeds the original maximum");
    assert_eq!(rejected.original().minimum, 1);
    println!("Rejected: {rejected}");

    let (original, pending, _) = rejected.into_parts();
    let updated = pending.maximum(8).label("batch").try_apply(original)?;
    assert_eq!((updated.minimum, updated.maximum), (6, 8));
    assert_eq!(updated.label.as_deref(), Some("batch"));

    let cleared = WorkerLimitsPatch::new().clear_label().try_apply(updated)?;
    assert!(cleared.label.is_none());
    println!(
        "Accepted: {}..={} workers, label cleared",
        cleared.minimum, cleared.maximum
    );
    Ok(())
}

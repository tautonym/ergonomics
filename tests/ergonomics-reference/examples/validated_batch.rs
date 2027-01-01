use ergonomics_reference::validated_batch::{Batch, BatchError};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let batch = Batch::new(vec!["job-1", "job-2"])?;
    assert_eq!(batch.items(), &["job-1", "job-2"]);
    let jobs = batch.into_inner();
    assert_eq!(jobs, ["job-1", "job-2"]);

    let rejected = Batch::<String>::new(Vec::new()).unwrap_err();
    let (items, cause) = rejected.into_parts();
    assert!(items.is_empty());
    assert_eq!(cause, BatchError::Empty);
    Ok(())
}

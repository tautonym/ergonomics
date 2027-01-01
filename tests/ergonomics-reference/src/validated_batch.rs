//! A checked generic tuple wrapper with selected views and owned extraction.
//!
//! Construction checks nonemptiness without normalizing, cloning, or replacing
//! the supplied vector. A rejected vector remains available through the
//! generated rejection. Reading does not extend borrows or freeze the elements.
//!
//! ```
//! use ergonomics_reference::validated_batch::{Batch, BatchError};
//!
//! let batch = Batch::new(vec!["first", "second"])?;
//! assert_eq!(batch.items(), &["first", "second"]);
//! assert_eq!(batch.into_inner(), vec!["first", "second"]);
//!
//! let rejected = Batch::<String>::new(Vec::new()).unwrap_err();
//! let (items, cause) = rejected.into_parts();
//! assert!(items.is_empty());
//! assert_eq!(cause, BatchError::Empty);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

/// A nonempty vector retaining its original allocation and element order.
#[derive(Debug, ergonomics::Validated, ergonomics::Access)]
#[validated(validate(nonempty::<T>), error = BatchError)]
pub struct Batch<T>(
    #[get(deref, name = items)]
    #[into(name = into_inner)]
    Vec<T>,
);

/// Why the batch could not be constructed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ergonomics::Error)]
pub enum BatchError {
    #[error("batch must not be empty")]
    Empty,
}

fn nonempty<T>(items: &[T]) -> Result<(), BatchError> {
    if items.is_empty() {
        Err(BatchError::Empty)
    } else {
        Ok(())
    }
}

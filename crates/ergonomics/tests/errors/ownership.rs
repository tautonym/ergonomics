use std::cell::Cell;
use std::error::Error as StdError;
use std::fmt;
use std::rc::Rc;

#[derive(Debug)]
struct TrackedError {
    allocation: Box<u8>,
    drops: Rc<Cell<usize>>,
}

impl fmt::Display for TrackedError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "tracked {}", self.allocation)
    }
}

impl StdError for TrackedError {}

impl Drop for TrackedError {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[derive(Debug, ergonomics::Error)]
#[error("failed: {0}")]
struct TrackedWrapper(#[from] TrackedError);

#[test]
fn conversions_move_non_clone_sources_once_and_preserve_drop_behavior() {
    let drops = Rc::new(Cell::new(0));
    let inner = TrackedError {
        allocation: Box::new(12),
        drops: Rc::clone(&drops),
    };
    let allocation = inner.allocation.as_ref() as *const u8;
    let error = TrackedWrapper::from(inner);
    assert_eq!(error.0.allocation.as_ref() as *const u8, allocation);
    assert_eq!(error.to_string(), "failed: tracked 12");
    assert_eq!(drops.get(), 0);
    assert!(std::ptr::eq(
        error
            .source()
            .expect("tracked cause")
            .downcast_ref::<TrackedError>()
            .expect("original type"),
        &error.0,
    ));
    drop(error);
    assert_eq!(drops.get(), 1);
}

#[derive(Debug, ergonomics::Error)]
#[error("wrapped {0}")]
struct GenericFrom<T>(#[from] T);

struct Unformatted(Box<u8>);

#[test]
fn conversion_construction_does_not_require_error_or_formatting_traits() {
    let value = Unformatted(Box::new(5));
    let allocation = value.0.as_ref() as *const u8;
    let wrapped = GenericFrom::from(value);
    assert_eq!(wrapped.0 .0.as_ref() as *const u8, allocation);
}

#[derive(ergonomics::Error)]
#[error("tag {tag}")]
struct Tagged<T> {
    tag: u8,
    payload: T,
}

impl<T> fmt::Debug for Tagged<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Tagged")
            .field("tag", &self.tag)
            .finish()
    }
}

#[test]
fn user_supplied_debug_does_not_add_bounds_to_unformatted_generic_context() {
    let error = Tagged {
        tag: 7,
        payload: Unformatted(Box::new(9)),
    };
    let standard: &dyn StdError = &error;
    assert_eq!(standard.to_string(), "tag 7");
    assert!(standard.source().is_none());
    assert_eq!(*error.payload.0, 9);
}

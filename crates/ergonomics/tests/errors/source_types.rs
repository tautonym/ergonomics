use super::{ContextError, LeafError};
use std::error::Error as StdError;
use std::sync::Arc;

#[derive(Debug, ergonomics::Error)]
#[error("reading {path}: {cause}")]
struct BorrowedContext<'a> {
    path: &'a str,
    #[source]
    cause: LeafError,
}

#[test]
fn context_may_borrow_non_static_data_while_its_cause_remains_downcastable() {
    let path = String::from("journal.log");
    let error = BorrowedContext {
        path: path.as_str(),
        cause: LeafError { code: 4 },
    };
    let standard: &dyn StdError = &error;
    assert_eq!(standard.to_string(), "reading journal.log: code 4");
    assert_eq!(
        standard
            .source()
            .expect("static cause target")
            .downcast_ref::<LeafError>()
            .expect("leaf")
            .code,
        4
    );
}

#[derive(Debug, ergonomics::Error)]
#[error(transparent)]
struct BorrowedTransparent<'a>(BorrowedContext<'a>);

#[test]
fn transparent_wrappers_do_not_require_the_delegated_inner_error_to_be_static() {
    let path = String::from("borrowed.log");
    let error = BorrowedTransparent(BorrowedContext {
        path: path.as_str(),
        cause: LeafError { code: 8 },
    });
    let standard: &dyn StdError = &error;
    assert_eq!(standard.to_string(), "reading borrowed.log: code 8");
    assert!(standard.source().expect("forwarded leaf").is::<LeafError>());
}

trait Backend {
    type Failure: StdError + 'static;
}

#[derive(Debug)]
struct LocalBackend;

impl Backend for LocalBackend {
    type Failure = LeafError;
}

#[derive(Debug, ergonomics::Error)]
#[error("{label} {bytes:?}: {cause}")]
struct AssociatedContext<'a, B: Backend, const N: usize>
where
    B::Failure: 'a,
{
    label: &'a str,
    bytes: &'a [u8; N],
    #[source]
    cause: B::Failure,
}

#[test]
fn associated_sources_keep_lifetimes_const_parameters_and_where_clauses() {
    let label = String::from("record");
    let error = AssociatedContext::<LocalBackend, 2> {
        label: label.as_str(),
        bytes: &[1, 2],
        cause: LeafError { code: 3 },
    };
    assert_eq!(error.to_string(), "record [1, 2]: code 3");
    assert!(error.source().expect("associated cause").is::<LeafError>());
}

#[derive(Debug, ergonomics::Error)]
#[error("pointer cause")]
struct PointerCause<P>(#[source(deref)] P);

#[test]
fn explicit_deref_sources_expose_sized_box_targets_without_boxing_again() {
    let error = PointerCause(Box::new(LeafError { code: 5 }));
    let leaf = error
        .source()
        .expect("deref cause")
        .downcast_ref::<LeafError>()
        .expect("target type rather than Box");
    assert!(std::ptr::eq(leaf, error.0.as_ref()));
}

#[test]
fn explicit_deref_sources_support_borrowed_errors_without_static_borrows() {
    let leaf = LeafError { code: 6 };
    let error = PointerCause(&leaf);
    let cause = error.source().expect("borrowed cause target");
    assert!(std::ptr::eq(
        cause.downcast_ref::<LeafError>().expect("leaf"),
        &leaf,
    ));
}

#[test]
fn explicit_deref_sources_support_error_trait_objects_and_auto_traits() {
    let plain: Box<dyn StdError> = Box::new(LeafError { code: 1 });
    let send: Box<dyn StdError + Send> = Box::new(LeafError { code: 2 });
    let sync: Box<dyn StdError + Sync> = Box::new(LeafError { code: 3 });
    let both: Arc<dyn StdError + Send + Sync> = Arc::new(LeafError { code: 4 });

    let plain = PointerCause(plain);
    let send = PointerCause(send);
    let sync = PointerCause(sync);
    let both = PointerCause(both);
    let errors: [&dyn StdError; 4] = [&plain, &send, &sync, &both];
    let codes: Vec<_> = errors
        .iter()
        .map(|error| {
            error
                .source()
                .expect("deref cause")
                .downcast_ref::<LeafError>()
                .expect("underlying concrete leaf")
                .code
        })
        .collect();
    assert_eq!(codes, [1, 2, 3, 4]);
}

#[derive(Debug, ergonomics::Error)]
#[error("boxed: {0}")]
struct BoxedFrom(
    #[from]
    #[source(deref)]
    Box<dyn StdError + Send + Sync>,
);

#[test]
fn conversion_and_explicit_deref_source_compose_for_boxed_trait_objects() {
    let source: Box<dyn StdError + Send + Sync> = Box::new(LeafError { code: 7 });
    let allocation = source
        .downcast_ref::<LeafError>()
        .expect("leaf before conversion") as *const LeafError;
    let error = BoxedFrom::from(source);
    assert_eq!(error.to_string(), "boxed: code 7");
    assert_eq!(
        error
            .source()
            .expect("deref source")
            .downcast_ref::<LeafError>()
            .expect("leaf after conversion") as *const LeafError,
        allocation,
    );
}

#[derive(Debug, ergonomics::Error)]
#[error(transparent)]
struct TransparentPointer<P>(#[source(deref)] P);

#[test]
fn transparent_deref_errors_forward_the_targets_source_chain() {
    let context: Box<dyn StdError> = Box::new(ContextError {
        request: 1,
        cause: LeafError { code: 2 },
    });
    let error = TransparentPointer(context);
    assert_eq!(error.to_string(), "request 1: code 2");
    assert!(error.source().expect("target's source").is::<LeafError>());
}

#[derive(Debug, ergonomics::Error)]
#[error("direct box")]
struct DirectBox(#[source] Box<LeafError>);

#[test]
fn direct_source_annotations_preserve_the_actual_field_type() {
    let error = DirectBox(Box::new(LeafError { code: 8 }));
    let source = error.source().expect("actual field is the cause");
    assert!(source.is::<Box<LeafError>>());
    assert!(!source.is::<LeafError>());
    assert!(std::ptr::eq(
        source.downcast_ref::<Box<LeafError>>().expect("box source"),
        &error.0,
    ));
}

#[derive(Debug, ergonomics::Error)]
#[error("erased direct cause")]
struct ErasedTail<E: ?Sized> {
    #[source]
    cause: E,
}

#[test]
fn direct_sources_can_be_unsized_error_trait_object_tail_fields() {
    let error = ErasedTail {
        cause: LeafError { code: 9 },
    };
    let erased: &ErasedTail<dyn StdError> = &error;
    let source = erased.source().expect("unsized cause");
    assert!(std::ptr::eq(
        source.downcast_ref::<LeafError>().expect("concrete leaf"),
        &error.cause,
    ));
}

use std::error::Error as StdError;

#[derive(Debug, ergonomics::Error)]
#[error("generic {0}")]
struct Generic<T>(#[from(no_source)] T);

struct Opaque(Box<u8>);

#[test]
fn constructing_a_generic_conversion_needs_no_formatting_traits() {
    let value = Opaque(Box::new(7));
    let allocation = value.0.as_ref() as *const u8;
    let error = Generic::from(value);
    assert_eq!(error.0 .0.as_ref() as *const u8, allocation);
}

#[derive(ergonomics::Debug, ergonomics::Error)]
#[debug(explicit)]
#[error("opaque value")]
struct Hidden<T: ?Sized>(
    #[from(no_source)]
    #[debug(redact)]
    T,
);

#[test]
fn the_outer_error_can_format_without_formatting_or_error_bounds_on_its_payload() {
    let error = Hidden::from(Opaque(Box::new(8)));
    let standard: &dyn StdError = &error;
    assert_eq!(standard.to_string(), "opaque value");
    assert!(standard.source().is_none());
    assert_eq!(format!("{error:?}"), "Hidden(\"[redacted]\")");
    assert_eq!(*error.0 .0, 8);
}

#[test]
fn sized_conversion_and_unsized_error_views_keep_separate_requirements() {
    let error = Hidden::from([1_u8, 2, 3]);
    let view: &Hidden<[u8]> = &error;
    assert_eq!(&view.0, &[1, 2, 3]);
    assert!(StdError::source(view).is_none());
    assert_eq!(format!("{view}"), "opaque value");
}

#[derive(Debug, ergonomics::Error)]
#[error("packet {0:?}")]
struct Packet<'input, const N: usize>(#[from(no_source)] &'input [u8; N]);

#[test]
fn borrowed_const_generic_payloads_preserve_the_original_reference() {
    let bytes = [3_u8, 5, 8];
    let error = Packet::from(&bytes);
    assert!(std::ptr::eq(error.0, &bytes));
    assert_eq!(error.to_string(), "packet [3, 5, 8]");
    assert!(error.source().is_none());
}

#[derive(Debug, ergonomics::Error)]
#[error("inner {0}")]
struct BorrowedInner<'input>(&'input str);

#[derive(Debug, ergonomics::Error)]
#[error("outer {0}")]
struct BorrowedOuter<'input>(#[from(no_source)] BorrowedInner<'input>);

#[test]
fn an_error_payload_itself_may_have_non_static_borrows() {
    let input = String::from("borrowed");
    let error = BorrowedOuter::from(BorrowedInner(input.as_str()));
    let standard: &dyn StdError = &error;
    assert_eq!(standard.to_string(), "outer inner borrowed");
    assert!(standard.source().is_none());
    assert!(std::ptr::eq(error.0 .0, input.as_str()));
}

#[test]
fn send_and_sync_follow_the_stored_value() {
    fn require_send_sync<T: Send + Sync>(value: T) -> T {
        value
    }
    let error = require_send_sync(Hidden::from(String::from("owned")));
    assert_eq!(error.0, "owned");
}

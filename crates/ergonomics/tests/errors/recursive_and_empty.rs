use std::error::Error as StdError;

#[derive(Debug, ergonomics::Error)]
enum RecursiveError {
    #[error("end")]
    End,
    #[error("next: {0}")]
    Next(#[source(deref)] Box<Self>),
}

#[test]
fn recursive_self_sources_remain_in_the_original_impl_scope() {
    let error = RecursiveError::Next(Box::new(RecursiveError::Next(Box::new(
        RecursiveError::End,
    ))));
    assert_eq!(error.to_string(), "next: next: end");
    let middle = error.source().expect("first recursive source");
    assert!(middle.is::<RecursiveError>());
    assert_eq!(middle.to_string(), "next: end");
    let end = middle.source().expect("second recursive source");
    assert_eq!(end.to_string(), "end");
    assert!(end.source().is_none());
}

#[derive(Debug, ergonomics::Error)]
enum Never {}

#[test]
fn empty_enums_can_implement_error_without_inventing_a_case() {
    fn requires_error<T: StdError>() {}
    requires_error::<Never>();
}

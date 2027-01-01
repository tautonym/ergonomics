use std::error::Error;

struct Secret(String);

#[derive(Debug, PartialEq, Eq, ergonomics::Error)]
#[error("rejected length {length}")]
struct DomainError {
    length: usize,
}

fn check(value: &Secret) -> Result<(), DomainError> {
    if value.0.is_empty() {
        Ok(())
    } else {
        Err(DomainError {
            length: value.0.len(),
        })
    }
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(check), error = DomainError)]
#[value(into_inner)]
struct Token(Secret);

fn reject() -> TokenRejection {
    Token::new(Secret(String::from("never-print-this")))
        .err()
        .unwrap()
}

#[test]
fn accepted_opaque_candidate_can_be_extracted() {
    let token = Token::new(Secret(String::new())).unwrap();
    assert!(token.into_inner().0.is_empty());
}

#[test]
fn rejection_debug_does_not_require_or_print_candidate_debug() {
    let rejection = reject();
    let debug = format!("{rejection:?}");
    assert_eq!(
        debug,
        "TokenRejection { error: DomainError { length: 16 }, .. }"
    );
    assert!(!debug.contains("never-print-this"));
    assert_eq!(rejection.value().0, "never-print-this");
}

#[test]
fn display_passes_the_formatter_to_the_domain_error() {
    let rejection = reject();
    assert_eq!(format!("{rejection}"), "rejected length 16");
    assert_eq!(
        format!("{rejection:>35.8}"),
        format!("{:>35.8}", rejection.error())
    );
}

#[test]
fn source_is_the_exact_stored_domain_error() {
    let rejection = reject();
    let source = rejection.source().unwrap();
    let concrete = source.downcast_ref::<DomainError>().unwrap();
    assert!(std::ptr::eq(concrete, rejection.error()));
    assert!(concrete.source().is_none());
}

#[test]
fn defaulted_rejection_error_type_is_public_and_recoverable() {
    let rejection: TokenRejection = reject();
    let (value, error): (Secret, DomainError) = rejection.into_parts();
    assert_eq!(value.0, "never-print-this");
    assert_eq!(error, DomainError { length: 16 });
}

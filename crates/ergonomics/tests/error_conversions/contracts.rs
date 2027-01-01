use std::error::Error as StdError;
use std::io;

#[derive(Debug, ergonomics::Error)]
#[error("invalid value: {0}")]
struct Text(#[from(no_source)] String);

fn reject_text(value: String) -> Result<(), Text> {
    Err(value)?;
    Ok(())
}

#[test]
fn non_error_text_converts_with_question_mark_into_a_leaf_error() {
    let error = reject_text(String::from("not-a-count")).unwrap_err();
    assert_eq!(error.to_string(), "invalid value: not-a-count");
    assert!(error.source().is_none());
    assert_eq!(error.0, "not-a-count");
}

#[derive(Debug, ergonomics::Error)]
#[error("code {source}")]
struct Named {
    #[from(no_source)]
    source: u16,
}

#[test]
fn a_named_payload_called_source_remains_ordinary_data() {
    let error = Named::from(17);
    assert_eq!(error.source, 17);
    assert_eq!(error.to_string(), "code 17");
    assert!(error.source().is_none());
}

#[derive(Debug, ergonomics::Error)]
#[error("borrowed {0}")]
struct Borrowed<'input>(#[from(no_source)] &'input str);

#[test]
fn a_borrowed_non_error_payload_needs_no_static_lifetime() {
    let input = String::from("payload");
    let error = Borrowed::from(input.as_str());
    let standard: &dyn StdError = &error;
    assert_eq!(standard.to_string(), "borrowed payload");
    assert!(standard.source().is_none());
    assert!(std::ptr::eq(error.0, input.as_str()));
}

#[derive(Debug, ergonomics::Error)]
#[error("leaf {0}")]
struct Leaf(u8);

#[derive(Debug, ergonomics::Error)]
enum Failure<'input> {
    #[error("input {0}")]
    Input(#[from(no_source)] &'input str),
    #[error("domain {0}")]
    Domain(#[from(no_source)] Leaf),
    #[error("I/O {0}")]
    Io(#[from] io::Error),
    #[error("context {context}: {cause}")]
    Context {
        context: &'input str,
        #[source]
        cause: Leaf,
    },
}

#[test]
fn mixed_enum_variants_keep_conversion_and_cause_policies_separate() {
    let input = String::from("queue");
    let failure = Failure::from(input.as_str());
    assert_eq!(failure.to_string(), "input queue");
    assert!(failure.source().is_none());

    let failure = Failure::from(Leaf(3));
    assert_eq!(failure.to_string(), "domain leaf 3");
    assert!(failure.source().is_none());

    let failure = Failure::from(io::Error::new(io::ErrorKind::TimedOut, "deadline"));
    let Failure::Io(inner) = &failure else {
        panic!("I/O conversion selects its variant");
    };
    assert!(std::ptr::eq(
        failure
            .source()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap(),
        inner,
    ));
}

#[test]
fn explicit_causes_in_a_mixed_enum_keep_their_downcast_identity() {
    let failure = Failure::Context {
        context: "read",
        cause: Leaf(9),
    };
    let Failure::Context { cause, .. } = &failure else {
        panic!("context variant");
    };
    assert!(std::ptr::eq(
        failure.source().unwrap().downcast_ref::<Leaf>().unwrap(),
        cause,
    ));
    assert_eq!(failure.to_string(), "context read: leaf 9");
}

#[derive(Debug, ergonomics::Error)]
#[error("trailing {0}")]
struct Trailing(#[from(no_source)] u8);

#[test]
fn the_option_accepts_an_ordinary_trailing_comma() {
    let error = Trailing::from(4);
    assert_eq!(error.to_string(), "trailing 4");
    assert!(error.source().is_none());
}

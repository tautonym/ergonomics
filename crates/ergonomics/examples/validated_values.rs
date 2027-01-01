//! Declarative normalization, ordered checks, and recoverable owned rejection.

#[derive(Debug, ergonomics::Error)]
enum LabelError {
    #[error("label must not be empty")]
    Empty,
    #[error("label contains a space")]
    Space,
}

fn lowercase(mut value: String) -> String {
    value.make_ascii_lowercase();
    value
}

fn nonempty(value: &str) -> Result<(), LabelError> {
    if value.is_empty() {
        Err(LabelError::Empty)
    } else {
        Ok(())
    }
}

fn no_spaces(value: &str) -> Result<(), LabelError> {
    if value.contains(' ') {
        Err(LabelError::Space)
    } else {
        Ok(())
    }
}

#[derive(Debug, ergonomics::Validated, ergonomics::Value, ergonomics::Display)]
#[validated(
    normalize(lowercase),
    validate(nonempty, no_spaces),
    error = LabelError,
    into,
)]
#[value(
    try_from = Self::new,
    from_str = Self::new,
    error = LabelRejection,
    as_ref(deref),
    into_inner,
)]
#[display(transparent)]
struct Label(String);

fn main() -> Result<(), LabelRejection> {
    let label: Label = "BILLING-WORKER".parse()?;
    assert_eq!(label.as_ref(), "billing-worker");
    println!("canonical label: {label}");

    let rejected = Label::new(String::from("BILLING WORKER")).unwrap_err();
    assert_eq!(rejected.value(), "billing worker");
    println!("validation error: {}", rejected.error());

    // Recovery returns the normalized candidate; normalization is not undone.
    let (mut candidate, _error) = rejected.into_parts();
    candidate.retain(|character| character != ' ');
    let repaired = Label::new(candidate)?;
    assert_eq!(repaired.into_inner(), "billingworker");
    Ok(())
}

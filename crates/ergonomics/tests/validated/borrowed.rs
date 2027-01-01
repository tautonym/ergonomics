fn trim(value: &str) -> &str {
    value.trim_ascii()
}

fn nonempty(value: &str) -> Result<(), &'static str> {
    if value.is_empty() {
        Err("empty")
    } else {
        Ok(())
    }
}

#[derive(Debug, ergonomics::Validated, ergonomics::Value)]
#[validated(normalize(trim), validate(nonempty), error = &'static str)]
#[value(as_ref(deref), into_inner)]
struct Borrowed<'a>(&'a str);

#[test]
fn borrowed_normalization_returns_an_original_subslice() {
    let text = String::from("  borrowed\t");
    let value = Borrowed::new(&text).unwrap();
    assert_eq!(value.as_ref(), "borrowed");
    assert_eq!(value.as_ref().as_ptr(), text[2..].as_ptr());
    let original: &str = value.into_inner();
    assert_eq!(original.as_ptr(), text[2..].as_ptr());
}

#[test]
fn borrowed_rejection_retains_normalized_reference() {
    let text = String::from(" \t\r\n");
    let rejection = Borrowed::new(&text).unwrap_err();
    assert_eq!(*rejection.value(), "");
    let (candidate, error) = rejection.into_parts();
    assert_eq!(candidate.as_ptr(), text[text.len()..].as_ptr());
    assert_eq!(error, "empty");
}

fn reject<'a>(value: &&'a str) -> Result<(), &'a str> {
    Err(*value)
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(normalize(trim), validate(reject), error = &'a str)]
#[value(as_ref(deref))]
struct BorrowingError<'a>(&'a str);

#[test]
fn domain_error_can_borrow_the_declared_input_lifetime() {
    let text = String::from(" held ");
    let result = BorrowingError::new(&text);
    let rejection: BorrowingErrorRejection<'_> = result.err().unwrap();
    assert_eq!(*rejection.value(), "held");
    assert_eq!(*rejection.error(), "held");
    assert_eq!(rejection.value().as_ptr(), rejection.error().as_ptr());
    let (candidate, error) = rejection.into_parts();
    assert_eq!(candidate.as_ptr(), error.as_ptr());
}

#[test]
fn non_static_error_still_formats_without_standard_error_trait() {
    let text = String::from(" sensitive ");
    let rejection = BorrowingError::new(&text).err().unwrap();
    assert_eq!(format!("{rejection}"), "sensitive");
    assert!(format!("{rejection:?}").contains("error"));
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(Self::check), error = ())]
#[value(into_inner)]
struct View<'a, T: ?Sized>(&'a T);

impl<T: ?Sized> View<'_, T> {
    fn check(_: &&T) -> Result<(), ()> {
        Ok(())
    }
}

#[test]
fn borrowed_unsized_generic_target_needs_no_extra_sized_or_clone_bound() {
    let text = String::from("unsized");
    let view = View::<str>::new(text.as_str()).unwrap();
    assert_eq!(view.into_inner().as_ptr(), text.as_ptr());
    let object: &dyn std::fmt::Display = &text;
    let view = View::new(object).unwrap();
    assert!(std::ptr::eq(view.into_inner(), object));
}

use std::rc::Rc;

struct Shared<T: ?Sized> {
    value: Rc<T>,
}

#[ergonomics::builder]
impl<T: ?Sized> Shared<T> {
    #[builder]
    fn new(value: Rc<T>) -> Self {
        Self { value }
    }
}

#[test]
fn omitted_inputs_and_output_do_not_make_the_builder_own_their_auto_traits() {
    fn assert_send_sync<T: Send + Sync>(_: &T) {}

    let pending = Shared::<str>::builder();
    assert_send_sync(&pending);
    let input: Rc<str> = Rc::from("shared");
    let value = pending.value(Rc::clone(&input)).build();
    assert!(Rc::ptr_eq(&value.value, &input));
}

struct CallSite {
    location: &'static std::panic::Location<'static>,
}

#[ergonomics::builder]
impl CallSite {
    #[track_caller]
    #[must_use = "inspect the recorded call site"]
    #[builder]
    fn new() -> Self {
        Self {
            location: std::panic::Location::caller(),
        }
    }
}

#[test]
fn track_caller_reports_the_build_call_site() {
    let expected = line!() + 1;
    let value = CallSite::builder().build();
    assert_eq!(value.location.file(), file!());
    assert_eq!(value.location.line(), expected);
}

struct OpaqueFailure<T>(T);

#[ergonomics::builder]
impl<T> OpaqueFailure<T> {
    #[builder]
    fn new(
        value: T,
        #[builder(default = false)] reject: bool,
    ) -> Result<Self, impl std::fmt::Display> {
        if reject {
            Err("rejected by the constructor")
        } else {
            Ok(Self(value))
        }
    }
}

#[test]
fn opaque_error_preserves_its_promised_trait_behavior() {
    let value = OpaqueFailure::builder()
        .value(7)
        .build()
        .ok()
        .expect("accepted");
    assert_eq!(value.0, 7);

    let error = OpaqueFailure::builder()
        .value(8)
        .reject(true)
        .build()
        .err()
        .expect("rejected");
    assert_eq!(error.to_string(), "rejected by the constructor");
}

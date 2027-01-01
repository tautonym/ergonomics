use std::cell::Cell;
use std::fmt::Display;

struct Mapped(usize);

#[ergonomics::builder]
impl Mapped {
    #[builder]
    fn new<T, F>(value: impl Into<T>, transform: F) -> Self
    where
        F: FnOnce(T) -> usize,
    {
        Self(transform(value.into()))
    }
}

#[test]
fn anonymous_inputs_do_not_add_hidden_entry_generic_arguments() {
    let calls = Cell::new(0);
    let pending = Mapped::builder::<String, _>()
        .value("mapped")
        .transform(|text: String| {
            calls.set(calls.get() + 1);
            text.len()
        });
    assert_eq!(calls.get(), 0);
    assert_eq!(pending.build().0, 6);
    assert_eq!(calls.get(), 1);
}

#[test]
fn named_generic_inference_can_flow_through_an_anonymous_input_bound() {
    let mapped = Mapped::builder()
        .transform(|value: u32| value as usize)
        .value(9_u8)
        .build();
    assert_eq!(mapped.0, 9);
}

struct Opaque;

#[ergonomics::builder]
impl Opaque {
    #[builder]
    fn new<T: Default + Display>(rejected: bool) -> Result<Self, impl Display> {
        if rejected {
            Err(T::default())
        } else {
            Ok(Self)
        }
    }
}

#[test]
fn method_generics_used_only_inside_an_opaque_error_reach_the_constructor() {
    let Err(error) = Opaque::builder::<u32>().rejected(true).build() else {
        panic!("expected rejection");
    };
    assert_eq!(error.to_string(), "0");
    assert!(Opaque::builder::<u64>().rejected(false).build().is_ok());
}

struct Borrowed<'owner>(&'owner str);

#[ergonomics::builder]
impl<'owner> Borrowed<'owner> {
    #[builder]
    fn new<T>(value: impl Into<T>, select: impl FnOnce(T) -> &'owner str) -> Self {
        Self(select(value.into()))
    }
}

#[test]
fn owner_lifetimes_and_method_types_survive_multiple_anonymous_inputs() {
    let owned = String::from("borrowed");
    let result = Borrowed::builder::<usize>()
        .value(3_u8)
        .select(|offset| &owned[offset..])
        .build();
    assert_eq!(result.0, "rowed");
}

struct OpaqueBorrow;

#[ergonomics::builder]
impl OpaqueBorrow {
    #[builder]
    fn new<'input, T: AsRef<str> + ?Sized>(
        input: &'input T,
        rejected: bool,
    ) -> Result<Self, impl Display + 'input> {
        if rejected {
            Err(input.as_ref())
        } else {
            Ok(Self)
        }
    }
}

#[test]
fn opaque_error_borrows_preserve_an_owned_success_and_a_borrowed_rejection() {
    let owned = {
        let input = String::from("temporary");
        OpaqueBorrow::builder::<str>()
            .input(input.as_str())
            .rejected(false)
            .build()
            .ok()
    };
    assert!(owned.is_some());
    let input = String::from("retained error");
    let Err(error) = OpaqueBorrow::builder().input(&input).rejected(true).build() else {
        panic!("expected borrowed error");
    };
    assert_eq!(error.to_string(), "retained error");
}

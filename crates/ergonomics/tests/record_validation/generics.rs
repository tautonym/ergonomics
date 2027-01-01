use core::marker::PhantomData;

struct Opaque(u8);
struct Failure;

fn allow<T: ?Sized>(_: &T) -> Result<(), Failure> {
    Ok(())
}

#[derive(ergonomics::Validate)]
#[validate(error = Failure)]
struct Generic<'a, T: ?Sized, const N: usize> {
    #[validate(allow::<T>)]
    borrowed: &'a T,
    #[validate(array::<N>)]
    bytes: [u8; N],
    _marker: PhantomData<fn() -> Failure>,
}

fn array<const N: usize>(_: &[u8; N]) -> Result<(), Failure> {
    if N > 1 {
        Ok(())
    } else {
        Err(Failure)
    }
}

fn check_generic<'a>(record: &Generic<'a, Opaque, 3>) -> Result<(), Failure> {
    let check: fn(&Generic<'a, Opaque, 3>) -> Result<(), Failure> =
        Generic::<'a, Opaque, 3>::validate;
    check(record)
}

#[test]
fn generic_lifetimes_and_consts_need_no_extra_traits() {
    let opaque = Opaque(7);
    let record = Generic {
        borrowed: &opaque,
        bytes: [1, 2, 3],
        _marker: PhantomData,
    };
    assert!(check_generic(&record).is_ok());
    assert_eq!(record.borrowed.0, 7);
    assert_eq!(record.bytes, [1, 2, 3]);
}

#[derive(ergonomics::Validate)]
#[validate(error = Failure)]
struct Tail<T: ?Sized> {
    #[validate(allow::<T>)]
    value: T,
}

#[test]
fn unsized_tails_validate_through_a_shared_borrow() {
    let sized = Tail {
        value: [1_u8, 2, 3],
    };
    let view: &Tail<[u8]> = &sized;
    let check: fn(&Tail<[u8]>) -> Result<(), Failure> = Tail::validate;
    assert!(check(view).is_ok());
    assert_eq!(&view.value, &[1, 2, 3]);
}

trait Policy {
    type Value;
    type Error;
    fn check(value: &Self::Value) -> Result<(), Self::Error>;
}

struct OpaquePolicy;

impl Policy for OpaquePolicy {
    type Value = Opaque;
    type Error = Failure;

    fn check(value: &Opaque) -> Result<(), Failure> {
        if value.0 == 5 {
            Ok(())
        } else {
            Err(Failure)
        }
    }
}

#[derive(ergonomics::Validate)]
#[validate(error = <P as Policy>::Error)]
struct Associated<P: Policy> {
    #[validate(<P as Policy>::check)]
    value: P::Value,
}

#[test]
fn qualified_associated_callbacks_keep_their_authored_bounds() {
    let good = Associated::<OpaquePolicy> { value: Opaque(5) };
    let bad = Associated::<OpaquePolicy> { value: Opaque(6) };
    assert!(good.validate().is_ok());
    assert!(bad.validate().is_err());
}

struct BorrowedFailure<'a>(&'a str);

fn reject_text(value: &str) -> Result<(), BorrowedFailure<'_>> {
    Err(BorrowedFailure(value))
}

#[derive(ergonomics::Validate)]
#[validate(error = BorrowedFailure<'_>)]
struct Text {
    #[validate(reject_text)]
    value: String,
}

#[test]
fn errors_can_borrow_owned_field_storage() {
    let text = Text {
        value: String::from("same allocation"),
    };
    let error = text.validate().unwrap_err();
    assert_eq!(error.0, text.value);
    assert_eq!(error.0.as_ptr(), text.value.as_ptr());
}

#[derive(ergonomics::Validate)]
#[validate(error = &'_ str, check(Self::check))]
struct OwnerError(String);

impl OwnerError {
    fn check(&self) -> Result<(), &str> {
        Err(&self.0)
    }
}

#[test]
fn owner_checks_preserve_receiver_bound_error_lifetimes() {
    let value = OwnerError(String::from("borrowed from owner"));
    let error = value.validate().unwrap_err();
    assert_eq!(error.as_ptr(), value.0.as_ptr());
}

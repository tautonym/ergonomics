use ergonomics::With;

struct NonClone(u8);
struct Failure;

trait Policy {
    type Error;
    fn check(value: &Self) -> Result<(), Self::Error>;
}

impl Policy for NonClone {
    type Error = Failure;
    fn check(value: &Self) -> Result<(), Self::Error> {
        if value.0 == 0 {
            Err(Failure)
        } else {
            Ok(())
        }
    }
}

#[derive(With)]
struct Generic<'a, T: Policy, const N: usize>
where
    [u8; N]: Sized,
{
    #[with(validate = <T as Policy>::check, error = T::Error)]
    value: T,
    borrowed: &'a str,
    bytes: [u8; N],
}

#[test]
fn associated_errors_and_where_bounds_keep_move_only_fields() {
    let local = String::from("borrowed");
    let value = Generic {
        value: NonClone(1),
        borrowed: &local,
        bytes: [4; 3],
    };
    let Ok(value) = value.with_value(NonClone(2)) else {
        panic!("valid value")
    };
    assert_eq!(value.value.0, 2);
    assert_eq!(value.borrowed, "borrowed");
    assert_eq!(value.bytes, [4; 3]);
}

fn borrowed<'a>(value: &&'a str) -> Result<(), &'a str> {
    if value.is_empty() {
        Ok(())
    } else {
        Err(*value)
    }
}

#[derive(With)]
struct Borrowed<'a> {
    #[with(validate = borrowed, error = &'a str)]
    text: &'a str,
}

#[test]
fn errors_can_retain_an_existing_borrow_without_static_bounds() {
    let local = String::from("not empty");
    let result = Borrowed { text: "" }.with_text(&local);
    let Err(error) = result else {
        panic!("must reject nonempty text")
    };
    assert_eq!(error.as_ptr(), local.as_ptr());
    assert_eq!(error, local);
    let Ok(value) = Borrowed { text: &local }.with_text("") else {
        panic!("valid empty text")
    };
    assert_eq!(value.text, "");
}

trait Limits {
    type Error;
    fn check<const MIN: u8>(value: &u8) -> Result<(), Self::Error>;
}

#[derive(With)]
struct Scoped {
    #[with(validate = <Self as Limits>::check::<2>, error = <Self as Limits>::Error)]
    value: u8,
    #[with(validate = Self::other, error = Failure)]
    other: u8,
}

impl Limits for Scoped {
    type Error = Failure;
    fn check<const MIN: u8>(value: &u8) -> Result<(), Self::Error> {
        if *value < MIN {
            Err(Failure)
        } else {
            Ok(())
        }
    }
}

impl Scoped {
    fn other(value: &u8) -> Result<(), Failure> {
        Self::check::<1>(value)
    }
}

#[test]
fn self_qualified_trait_paths_and_turbofish_keep_owner_scope() {
    let Ok(value) = (Scoped { value: 2, other: 1 }).with_value(4) else {
        panic!("valid value")
    };
    let Ok(value) = value.with_other(3) else {
        panic!("valid value")
    };
    assert_eq!((value.value, value.other), (4, 3));
}

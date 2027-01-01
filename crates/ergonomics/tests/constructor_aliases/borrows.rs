type Reply<'e, T> = core::result::Result<T, &'e str>;

struct Borrowed<'a>(&'a mut u8);

#[ergonomics::builder]
impl<'a> Borrowed<'a> {
    #[builder]
    fn new<'e>(value: &'a mut u8, error: Option<&'e str>) -> Reply<'e, Self> {
        match error {
            Some(error) => Err(error),
            None => Ok(Self(value)),
        }
    }
}

#[test]
fn mutable_success_borrows_keep_the_original_storage_and_duration() {
    let mut source = 4;
    let value = Borrowed::builder().value(&mut source).build().unwrap();
    *value.0 += 3;
    assert_eq!(source, 7);
}

#[test]
fn a_borrowed_error_retains_its_own_independent_lifetime() {
    let error = String::from("blocked");
    let output = {
        let mut short = 1;
        Borrowed::builder()
            .value(&mut short)
            .error(error.as_str())
            .build()
            .err()
            .expect("authored rejection")
    };
    assert_eq!(output.as_ptr(), error.as_ptr());
}

struct Length(usize);

#[ergonomics::builder]
impl Length {
    #[builder]
    fn new<'a>(value: &'a str) -> Reply<'static, Self> {
        Ok(Self(value.len()))
    }
}

#[test]
fn an_owned_alias_result_can_outlive_an_input_only_borrow() {
    let output = {
        let text = String::from("owned");
        Length::builder().value(text.as_str()).build().unwrap()
    };
    assert_eq!(output.0, 5);
}

struct MutableError;
type MutableReply<'a, T> = core::result::Result<T, &'a mut u8>;

#[ergonomics::builder]
impl MutableError {
    #[builder]
    fn new<'a>(error: &'a mut u8) -> MutableReply<'a, Self> {
        Err(error)
    }
}

#[test]
fn an_exclusive_error_reference_moves_back_to_the_caller() {
    let mut source = 2;
    let Err(error) = MutableError::builder().error(&mut source).build() else {
        panic!("constructor always returns its error");
    };
    *error = 9;
    assert_eq!(source, 9);
}

struct ShortOwner<'a>(&'a str);
type BorrowedReply<'a> = core::result::Result<ShortOwner<'a>, &'a str>;

#[ergonomics::builder]
impl<'a> ShortOwner<'a> {
    #[builder]
    fn new(value: &'a str) -> BorrowedReply<'a> {
        Ok(Self(value))
    }
}

#[test]
fn an_alias_can_spell_the_owner_and_shared_lifetime_without_self() {
    let input = String::from("borrowed");
    let value = ShortOwner::builder().value(input.as_str()).build().unwrap();
    assert_eq!(value.0.as_ptr(), input.as_ptr());
}

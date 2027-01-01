#[derive(Debug, PartialEq)]
struct Rejected(u8);

type Reply<T> = core::result::Result<T, Rejected>;
type Defaulted<T, E = Rejected> = core::result::Result<T, E>;
type Chained<T> = Reply<T>;
type ErrorFirst<E, T> = core::result::Result<T, E>;

#[derive(Debug)]
struct Named(u8);

#[ergonomics::builder]
impl Named {
    #[builder]
    fn new(value: u8) -> Reply<Self> {
        if value == 0 {
            Err(Rejected(value))
        } else {
            Ok(Self(value))
        }
    }
}

#[test]
fn one_parameter_alias_keeps_success_error_and_direct_constructor() {
    let value: Reply<Named> = Named::builder().value(7).build();
    assert_eq!(value.unwrap().0, Named::new(7).unwrap().0);
    assert_eq!(Named::builder().value(0).build().unwrap_err(), Rejected(0));
}

struct DefaultError(u8);

#[ergonomics::builder]
impl DefaultError {
    #[builder]
    fn new(value: u8) -> Defaulted<Self> {
        Ok(Self(value))
    }
}

struct ExplicitError(u8);

#[ergonomics::builder]
impl ExplicitError {
    #[builder]
    fn new(value: u8) -> Defaulted<Self, &'static str> {
        Ok(Self(value))
    }
}

#[test]
fn defaulted_and_explicit_alias_error_arguments_are_preserved() {
    assert_eq!(DefaultError::builder().value(3).build().unwrap().0, 3);
    let result: Defaulted<ExplicitError, &'static str> = ExplicitError::builder().value(8).build();
    assert_eq!(result.unwrap().0, 8);
}

type FixedReply = Reply<Fixed>;
struct Fixed;

#[ergonomics::builder]
impl Fixed {
    #[builder]
    fn new() -> FixedReply {
        Ok(Self)
    }
}

#[test]
fn zero_argument_alias_and_constructor_work_without_hints() {
    let result: FixedReply = Fixed::builder().build();
    assert!(result.is_ok());
}

struct Linked(u8);

#[ergonomics::builder]
impl Linked {
    #[builder]
    fn new(value: u8) -> Chained<Self> {
        Ok(Self(value))
    }
}

struct Reordered(u8);

#[ergonomics::builder]
impl Reordered {
    #[builder]
    fn new(value: u8) -> ErrorFirst<Rejected, Self> {
        Ok(Self(value))
    }
}

#[test]
fn aliases_do_not_require_a_particular_name_or_success_argument_position() {
    assert_eq!(Linked::builder().value(5).build().unwrap().0, 5);
    assert_eq!(Reordered::builder().value(9).build().unwrap().0, 9);
}

struct External(u8);

#[ergonomics::builder]
impl External {
    #[builder]
    fn new(value: u8) -> std::io::Result<Self> {
        if value == 0 {
            Err(std::io::Error::other("zero"))
        } else {
            Ok(Self(value))
        }
    }
}

#[test]
fn a_standard_library_alias_preserves_its_concrete_error() {
    assert_eq!(External::builder().value(6).build().unwrap().0, 6);
    let Err(error) = External::builder().value(0).build() else {
        panic!("zero must fail");
    };
    assert_eq!(error.kind(), std::io::ErrorKind::Other);
    assert_eq!(error.to_string(), "zero");
}

mod named_result {
    pub type Result<T> = core::result::Result<T, super::Rejected>;
    pub struct Item(pub u8);

    #[ergonomics::builder]
    impl Item {
        #[builder]
        pub fn new(value: u8) -> Result<Self> {
            Ok(Self(value))
        }
    }
}

#[test]
fn a_local_one_parameter_result_alias_is_not_confused_with_core_arity() {
    assert_eq!(
        named_result::Item::builder().value(11).build().unwrap().0,
        11
    );
}

mod model {
    pub struct Specialized<T>(pub T);
}

#[ergonomics::builder]
impl<T> model::Specialized<Vec<T>> {
    #[builder]
    fn new(values: Vec<T>) -> Reply<model::Specialized<Vec<T>>> {
        Ok(Self(values))
    }
}

#[test]
fn qualified_specialized_owners_keep_their_actual_type() {
    let value: Reply<model::Specialized<Vec<u8>>> =
        model::Specialized::builder().values(vec![1, 2]).build();
    assert_eq!(value.unwrap().0, [1, 2]);
}

enum Choice {
    Selected(u8),
}

#[ergonomics::builder]
impl Choice {
    #[builder]
    fn new(value: u8) -> Reply<Self> {
        Ok(Self::Selected(value))
    }
}

#[test]
fn alias_constructors_can_finish_an_enum_owner() {
    let Choice::Selected(value) = Choice::builder().value(12).build().unwrap();
    assert_eq!(value, 12);
}

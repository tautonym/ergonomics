struct Value<T>(T);

#[ergonomics::builder]
impl<T> Value<T> {
    #[builder]
    fn new<U: Into<T>>(value: U) -> Self {
        Self(value.into())
    }
}

#[test]
fn owner_and_method_types_infer_from_result_and_inputs() {
    let value: Value<u64> = Value::builder().value(7_u16).build();
    assert_eq!(value.0, 7);
}

#[test]
fn entry_turbofish_contains_only_method_arguments() {
    let built = Value::<u64>::builder::<u16>().value(11).build();
    let direct = Value::<u64>::new::<u16>(11);
    assert_eq!(built.0, direct.0);
}

struct Window<const LIMIT: usize>(usize);

#[ergonomics::builder]
impl<const LIMIT: usize> Window<LIMIT> {
    #[builder]
    fn new<T: Into<usize>, const N: usize>(values: [T; N]) -> Self {
        Self(values.into_iter().map(Into::into).sum::<usize>().min(LIMIT))
    }
}

#[test]
fn method_consts_infer_from_array_inputs_independently_of_owner_consts() {
    let inferred: Window<9> = Window::builder().values([2_u8, 3, 5]).build();
    let explicit = Window::<20>::builder::<u8, 2>().values([4, 6]).build();
    assert_eq!(inferred.0, 9);
    assert_eq!(explicit.0, 10);
}

trait Policy {
    const CODE: usize;
}

struct Selected;
impl Policy for Selected {
    const CODE: usize = 7;
}

struct Stamp(usize);

#[ergonomics::builder]
impl Stamp {
    #[builder]
    fn new<P: Policy, const N: usize>() -> Self {
        Self(P::CODE + N)
    }
}

#[test]
fn zero_input_type_and_const_arguments_reach_the_original_constructor() {
    assert_eq!(Stamp::builder::<Selected, 4>().build().0, 11);
    assert_eq!(Stamp::new::<Selected, 4>().0, 11);
}

struct N(usize);

#[ergonomics::builder]
impl N {
    #[builder]
    fn new<const N: usize>() -> Self {
        Self(N)
    }
}

#[test]
fn const_arguments_remain_values_when_a_type_has_the_same_name() {
    assert_eq!(N::builder::<13>().build().0, 13);
}

#[derive(Debug, PartialEq)]
struct Code(u8);

impl From<u8> for Code {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

struct Checked(u8);

#[ergonomics::builder]
impl Checked {
    #[builder]
    fn new<E: From<u8>>(value: u8) -> Result<Self, E> {
        if value == 0 {
            Err(E::from(value))
        } else {
            Ok(Self(value))
        }
    }
}

#[test]
fn output_only_error_generic_can_be_explicit_or_inferred() {
    let rejected: Result<Checked, Code> = Checked::builder().value(0).build();
    assert!(matches!(rejected, Err(Code(0))));
    let accepted = Checked::builder::<Code>().value(5).build().unwrap();
    assert_eq!(accepted.0, 5);
}

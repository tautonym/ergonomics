type Parsed<'e, T> = core::result::Result<T, &'e str>;

struct Batch<'a, T> {
    label: &'a str,
    data: T,
    count: usize,
}

#[ergonomics::builder]
impl<'owner, T> Batch<'owner, T> {
    #[builder]
    fn new<'error, U, const N: usize>(
        label: &'owner str,
        values: [U; N],
        parse: impl FnOnce([U; N]) -> Parsed<'error, T>,
    ) -> Parsed<'error, Self> {
        Ok(Self {
            label,
            data: parse(values)?,
            count: N,
        })
    }
}

#[test]
fn owner_method_const_and_anonymous_inputs_compose_with_an_alias() {
    let label = String::from("events");
    let result: Parsed<'_, Batch<'_, Vec<u16>>> = Batch::builder()
        .values([4_u8, 9])
        .parse(|values: [u8; 2]| Ok(values.map(u16::from).to_vec()))
        .label(&label)
        .build();
    let batch = result.unwrap();
    assert_eq!(batch.label, "events");
    assert_eq!(batch.data, [4, 9]);
    assert_eq!(batch.count, 2);
}

#[test]
fn explicit_method_arguments_and_borrowed_errors_are_retained() {
    let message = String::from("invalid batch");
    let result: Parsed<'_, Batch<'_, usize>> = Batch::builder::<u8, 1>()
        .label("audit")
        .values([0])
        .parse(|_| Err(message.as_str()))
        .build();
    let Err(error) = result else {
        panic!("parser must fail");
    };
    assert_eq!(error.as_ptr(), message.as_ptr());
}

trait Family {
    type Reply<T>;
}

struct TextErrors;
impl Family for TextErrors {
    type Reply<T> = Parsed<'static, T>;
}

struct Projected(u8);

#[ergonomics::builder]
impl Projected {
    #[builder]
    fn new(value: u8) -> <TextErrors as Family>::Reply<Self> {
        Ok(Self(value))
    }
}

#[test]
fn a_qualified_associated_result_type_is_checked_by_rust() {
    let result: <TextErrors as Family>::Reply<Projected> = Projected::builder().value(7).build();
    assert_eq!(result.unwrap().0, 7);
}

struct GenericProjection<T>(T);

#[ergonomics::builder]
impl<T> GenericProjection<T> {
    #[builder]
    fn new<P, E>(value: T) -> P::Reply<Self>
    where
        P: Family<Reply<Self> = core::result::Result<Self, E>>,
    {
        Ok(Self(value))
    }
}

#[test]
fn an_authored_projection_equality_reaches_the_generated_finalizer() {
    let result = GenericProjection::builder::<TextErrors, &'static str>()
        .value(String::from("retained"))
        .build();
    assert_eq!(result.unwrap().0, "retained");
}

struct ErrorsOnly;

#[ergonomics::builder]
impl ErrorsOnly {
    #[builder]
    fn new<E: From<u8>>(value: u8) -> core::result::Result<Self, E> {
        Err(value.into())
    }
}

type ErrorFirst<E, T> = core::result::Result<T, E>;
struct AliasedErrorsOnly;

#[ergonomics::builder]
impl AliasedErrorsOnly {
    #[builder]
    fn new<E: From<u8>>(value: u8) -> ErrorFirst<E, Self> {
        Err(value.into())
    }
}

#[test]
fn error_only_generics_keep_their_explicit_entry_arguments() {
    let direct = ErrorsOnly::builder::<u16>().value(23).build();
    let alias = AliasedErrorsOnly::builder::<u16>().value(23).build();
    assert!(matches!(direct, Err(23_u16)));
    assert!(matches!(alias, Err(23_u16)));
}

struct Defaulted<T>(T);

#[ergonomics::builder]
impl<T> Defaulted<T> {
    #[builder]
    fn new(#[builder(default)] value: T) -> Parsed<'static, Self> {
        Ok(Self(value))
    }
}

#[test]
fn supplied_generic_values_do_not_gain_default_or_clone_bounds() {
    struct MoveOnly(u8);
    let supplied = Defaulted::builder().value(MoveOnly(5)).build().unwrap();
    let omitted = Defaulted::<u8>::builder().build().unwrap();
    assert_eq!(supplied.0 .0, 5);
    assert_eq!(omitted.0, 0);
}

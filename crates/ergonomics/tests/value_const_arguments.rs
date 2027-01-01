//! A type named N must not capture a same-named const parameter in generated APIs.

pub struct N;

pub struct Token(pub u8);

#[derive(ergonomics::Value)]
#[value(from, as_ref, into_inner)]
pub struct Array<const N: usize>([Token; N]);

#[test]
fn direct_conversion_view_and_extraction_keep_const_arguments() {
    let value: Array<2> = [Token(3), Token(5)].into();
    let borrowed: &[Token; 2] = value.as_ref();
    assert_eq!(borrowed[0].0, 3);
    let [first, second] = value.into_inner();
    assert_eq!((first.0, second.0), (3, 5));
}

#[derive(ergonomics::Value)]
#[value(from, as_ref, into_inner)]
pub struct Borrowed<'a, T = Token, const N: usize = 2>(&'a [T; N]);

#[test]
fn borrowed_defaults_keep_lifetimes_types_and_braced_const_arguments() {
    let input = [Token(8), Token(9)];
    let value: Borrowed<'_> = (&input).into();
    let view: &&[Token; 2] = value.as_ref();
    assert!(std::ptr::eq(*view, &input));
    let recovered: &[Token; 2] = value.into_inner();
    assert!(std::ptr::eq(recovered, &input));
}

#[derive(ergonomics::Value)]
#[value(from, as_ref(deref), into_inner)]
pub struct Buffer<const N: usize>(Box<[Token; N]>);

#[test]
fn dereferenced_views_preserve_allocation_without_clone_requirements() {
    let input = Box::new([Token(2), Token(7)]);
    let address = input.as_ref() as *const [Token; 2];
    let value = Buffer::<2>::from(input);
    assert_eq!(value.as_ref() as *const [Token; 2], address);
    let recovered = value.into_inner();
    assert_eq!(recovered.as_ref() as *const [Token; 2], address);
}

#[derive(ergonomics::Value)]
#[value(
    try_from = Self::new,
    from_str = Self::parse,
    error = &'static str,
    as_ref,
    into_inner,
)]
pub struct Checked<const N: usize>([u8; N]);

impl<const N: usize> Checked<{ N }> {
    fn new(value: [u8; N]) -> Result<Self, &'static str> {
        if value.iter().all(u8::is_ascii_alphabetic) {
            Ok(Self(value))
        } else {
            Err("expected ASCII letters")
        }
    }

    fn parse(value: &str) -> Result<Self, &'static str> {
        let value = value.as_bytes().try_into().map_err(|_| "wrong length")?;
        Self::new(value)
    }
}

#[test]
fn checked_conversion_and_parsing_keep_declared_errors_and_const_arguments() {
    let value = Checked::<2>::try_from(*b"ab").unwrap();
    assert_eq!(value.as_ref(), b"ab");
    let parsed: Checked<2> = "cd".parse().unwrap();
    assert_eq!(parsed.into_inner(), *b"cd");
    let failure = Checked::<2>::try_from(*b"a1").err().unwrap();
    assert_eq!(failure, "expected ASCII letters");
    assert_eq!("a".parse::<Checked<2>>().err().unwrap(), "wrong length");
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(normalize(Self::trim), validate(Self::bounded), error = &'static str, into)]
#[value(
    try_from = Self::new,
    from_str = Self::new,
    error = LabelRejection<{ N }>,
    as_ref(deref),
    into_inner,
)]
pub struct Label<const N: usize>(String);

impl<const N: usize> Label<{ N }> {
    fn trim(value: String) -> String {
        value.trim().to_owned()
    }

    fn bounded(value: &str) -> Result<(), &'static str> {
        if value.len() <= N {
            Ok(())
        } else {
            Err("label exceeds its byte limit")
        }
    }
}

#[test]
fn checked_construction_composes_with_all_selected_value_adapters() {
    let direct = Label::<3>::new(" cat ").unwrap();
    let converted = Label::<3>::try_from(String::from(" cat ")).unwrap();
    let parsed: Label<3> = " cat ".parse().unwrap();
    assert_eq!(direct.as_ref(), "cat");
    assert_eq!(converted.as_ref(), direct.as_ref());
    assert_eq!(parsed.into_inner(), "cat");
}

#[test]
fn composed_adapters_preserve_typed_candidate_recovery() {
    let failure: LabelRejection<2> = " cat ".parse::<Label<2>>().err().unwrap();
    assert_eq!(failure.value(), "cat");
    assert_eq!(*failure.error(), "label exceeds its byte limit");
    let (candidate, cause) = failure.into_parts();
    assert_eq!(candidate, "cat");
    assert_eq!(cause, "label exceeds its byte limit");
}

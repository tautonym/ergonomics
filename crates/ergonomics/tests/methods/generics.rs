struct Encoder {
    prefix: u8,
}

#[ergonomics::method]
fn carry<T, const N: usize>(
    encoder: &Encoder,
    value: T,
    label: impl Into<String>,
) -> (u8, T, String, usize)
where
    T: std::fmt::Debug,
{
    (encoder.prefix, value, label.into(), N)
}

#[ergonomics::method]
fn marker<T, const UNUSED: usize>(encoder: &Encoder, value: T) -> (T, u8) {
    (value, encoder.prefix)
}

#[ergonomics::method]
fn decode<T, const N: usize>(encoder: &Encoder) -> [T; N]
where
    T: From<u8>,
{
    std::array::from_fn(|_| T::from(encoder.prefix))
}

trait Produce {
    type Value;

    fn produce(self) -> Self::Value;
}

impl Produce for (String, usize) {
    type Value = String;

    fn produce(self) -> String {
        self.0.repeat(self.1)
    }
}

#[ergonomics::method]
fn produce<P>(encoder: &Encoder, producer: P) -> (u8, P::Value)
where
    P: Produce,
{
    (encoder.prefix, P::produce(producer))
}

#[ergonomics::method]
fn split<'owner, 'text, T>(
    encoder: &'owner Encoder,
    value: &'text T,
    key: &str,
) -> (&'owner u8, &'text str)
where
    T: AsRef<str>,
{
    assert_eq!(key, "text");
    (&encoder.prefix, value.as_ref())
}

#[test]
fn named_type_and_const_arguments_coexist_with_impl_trait_inputs() {
    let encoder = Encoder { prefix: 7 };
    let expected = (7, String::from("body"), String::from("label"), 13);
    assert_eq!(
        encoder.carry::<String, 13>("body".into(), "label"),
        expected
    );
    assert_eq!(
        carry::<String, 13>(&encoder, "body".into(), "label"),
        expected
    );
}

#[test]
fn non_inferable_type_and_unused_const_arguments_are_forwarded_explicitly() {
    let encoder = Encoder { prefix: 11 };
    assert_eq!(encoder.decode::<u64, 3>(), [11_u64; 3]);
    assert_eq!(decode::<u64, 3>(&encoder), [11_u64; 3]);
    assert_eq!(
        encoder.marker::<String, 29>("owned".into()),
        ("owned".into(), 11)
    );
    assert_eq!(marker::<_, 31>(&encoder, 5), (5, 11));
}

#[test]
fn where_clauses_and_associated_outputs_remain_authored() {
    let encoder = Encoder { prefix: 3 };
    assert_eq!(encoder.produce((String::from("ab"), 2)), (3, "abab".into()));
    assert_eq!(
        produce(&encoder, (String::from("cd"), 2)),
        (3, "cdcd".into())
    );
}

#[test]
fn lifetime_parameters_remain_inferred_when_type_parameters_are_explicit() {
    let encoder = Encoder { prefix: 19 };
    let text = String::from("borrowed");
    let (prefix, retained) = {
        let key = String::from("text");
        encoder.split::<String>(&text, &key)
    };
    let direct = split::<String>(&encoder, &text, "text");
    assert!(std::ptr::eq(prefix, direct.0));
    assert!(std::ptr::eq(retained, direct.1));
    assert_eq!((*prefix, retained), (19, "borrowed"));
}

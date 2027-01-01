struct Value<T>(T);

#[ergonomics::method]
fn byte(value: &Value<u8>) -> u8 {
    value.0
}

#[ergonomics::method]
fn total(value: &Value<Vec<u8>>) -> u16 {
    value.0.iter().map(|byte| u16::from(*byte)).sum()
}

#[ergonomics::method]
fn tagged<U>(value: &Value<u8>, tag: U) -> (u8, U) {
    (value.0, tag)
}

#[ergonomics::method]
fn static_text(value: Value<&'static str>) -> &'static str {
    value.0
}

#[test]
fn fully_concrete_type_specialization_keeps_its_type() {
    assert_eq!(Value(9_u8).byte(), 9);
    assert_eq!(Value(9_u8).byte(), byte(&Value(9_u8)));
}

#[test]
fn nested_concrete_type_specialization_does_not_infer_an_owner_parameter() {
    let value = Value(vec![1, 2, 3]);
    assert_eq!(value.total(), 6);
    assert_eq!(value.total(), total(&value));
}

#[test]
fn method_generics_stay_method_local_on_a_specialized_owner() {
    let value = Value(7_u8);
    assert_eq!(value.tagged::<&str>("tag"), (7, "tag"));
    assert_eq!(
        tagged(&value, String::from("owned")),
        (7, String::from("owned"))
    );
}

#[test]
fn borrowed_concrete_specialization_returns_its_explicit_static_lifetime() {
    assert_eq!(Value("static").static_text(), "static");
    assert_eq!(static_text(Value("direct")), "direct");
}

struct Fixed<const N: usize>([u8; N]);

#[ergonomics::method]
const fn pair(fixed: &Fixed<2>) -> &[u8; 2] {
    &fixed.0
}

const PAIR: &[u8; 2] = Fixed([3, 5]).pair();

#[test]
fn literal_const_specialization_retains_const_evaluation() {
    assert_eq!(PAIR, &[3, 5]);
    let fixed = Fixed([8, 13]);
    assert_eq!(fixed.pair(), pair(&fixed));
}

type Alias<T> = Value<T>;

#[ergonomics::method]
fn alias_value<T>(owner: Alias<T>) -> T {
    owner.0
}

#[test]
fn rust_resolves_a_local_nominal_type_alias() {
    let value = String::from("alias");
    let address = value.as_ptr();
    let output = Value(value).alias_value();
    assert_eq!(output.as_ptr(), address);
    let direct = alias_value(Value(output));
    assert_eq!(direct.as_ptr(), address);
}

mod names {
    pub(super) struct N;
}

#[ergonomics::method]
fn concrete_name<const N: usize>(_owner: &Value<names::N>) -> usize {
    N
}

#[test]
fn qualified_concrete_name_does_not_capture_a_same_named_method_constant() {
    let owner = Value(names::N);
    assert_eq!(owner.concrete_name::<7>(), 7);
    assert_eq!(concrete_name::<9>(&owner), 9);
}

struct Mixed<T, U, const N: usize>(T, U, [u8; N]);

#[ergonomics::method]
fn parts<U, T, const N: usize>(owner: Mixed<T, u8, N>, tag: U) -> (T, u8, U, usize) {
    (owner.0, owner.1, tag, owner.2.len())
}

#[test]
fn partially_concrete_owner_selects_only_direct_type_and_const_parameters() {
    let observed = Mixed(String::from("value"), 7_u8, [0; 3]).parts::<&str>("tag");
    assert_eq!(observed, (String::from("value"), 7, "tag", 3));
    let direct = parts(Mixed(String::from("value"), 7_u8, [0; 3]), "tag");
    assert_eq!(observed, direct);
}

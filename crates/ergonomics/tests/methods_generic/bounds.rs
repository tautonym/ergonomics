trait Base {
    fn prefix(&self) -> &str;
}

trait Encode<U> {
    fn encode(&self, value: U) -> String;
}

struct Codec(String);

impl Base for Codec {
    fn prefix(&self) -> &str {
        &self.0
    }
}

impl Encode<u16> for Codec {
    fn encode(&self, value: u16) -> String {
        format!("{}:{value}", self.prefix())
    }
}

impl Encode<&str> for Codec {
    fn encode(&self, value: &str) -> String {
        format!("{}:{value}", self.prefix())
    }
}

struct Client<T: Base>(T);

#[ergonomics::method]
fn inline<T: Base + Encode<U>, U>(client: &Client<T>, value: U) -> String {
    client.0.encode(value)
}

#[ergonomics::method]
fn predicate<T, U>(client: &Client<T>, value: U) -> String
where
    T: Base + Encode<U>,
{
    client.0.encode(value)
}

#[test]
fn inline_owner_bound_and_cross_bound_keep_distinct_scopes() {
    let client = Client(Codec(String::from("item")));
    assert_eq!(client.inline::<u16>(7), "item:7");
    assert_eq!(client.inline::<&str>("ready"), "item:ready");
    assert_eq!(client.inline::<u16>(9), inline(&client, 9_u16));
}

#[test]
fn mixed_where_predicate_establishes_owner_well_formedness_and_method_bound() {
    let client = Client(Codec(String::from("item")));
    assert_eq!(client.predicate::<u16>(3), "item:3");
    assert_eq!(client.predicate::<&str>("ok"), predicate(&client, "ok"));
}

struct Sequence<T: Iterator>(T);

#[ergonomics::method]
fn next<T>(sequence: &mut Sequence<T>) -> Option<T::Item>
where
    T: Iterator,
{
    sequence.0.next()
}

#[test]
fn associated_output_types_retain_the_owner_bound() {
    let mut sequence = Sequence([String::from("first"), String::from("second")].into_iter());
    assert_eq!(sequence.next(), Some(String::from("first")));
    assert_eq!(next(&mut sequence), Some(String::from("second")));
    assert_eq!(sequence.next(), None);
}

struct View<T: ?Sized>(T);

#[ergonomics::method]
fn view<T: ?Sized>(owner: &View<T>) -> &T {
    &owner.0
}

#[ergonomics::method]
fn where_view<T>(owner: &View<T>) -> &T
where
    T: ?Sized,
{
    &owner.0
}

#[test]
fn inline_relaxed_sized_owner_remains_usable_with_a_slice() {
    let storage = View([1_u8, 2, 3]);
    let view: &View<[u8]> = &storage;
    assert_eq!(view.view(), [1, 2, 3]);
    assert!(std::ptr::eq(view.view(), self::view(view)));
}

#[test]
fn where_relaxed_sized_owner_is_not_reintroduced_on_the_method() {
    let storage = View([5_u8, 8]);
    let view: &View<[u8]> = &storage;
    assert_eq!(view.where_view(), [5, 8]);
    assert!(std::ptr::eq(view.where_view(), where_view(view)));
}

struct Owned<T>(T);

#[ergonomics::method]
fn convert<U, T>(owner: Owned<T>) -> U
where
    U: From<T>,
{
    U::from(owner.0)
}

#[test]
fn method_parameter_in_bounded_type_stays_method_local() {
    assert_eq!(Owned(7_u8).convert::<u16>(), 7_u16);
    assert_eq!(convert::<u16, _>(Owned(9_u8)), 9_u16);
}

#[ergonomics::method]
fn next_as<T, U>(sequence: &mut Sequence<T>) -> Option<U>
where
    T: Iterator,
    T: Iterator<Item = U>,
{
    sequence.0.next()
}

#[test]
fn explicit_owner_requirement_stays_separate_from_associated_item_equality() {
    let mut sequence = Sequence([String::from("first"), String::from("second")].into_iter());
    assert_eq!(sequence.next_as::<String>(), Some(String::from("first")));
    assert_eq!(next_as(&mut sequence), Some(String::from("second")));
}

#[deprecated(note = "exercise authored lint routing")]
trait Legacy {
    fn value(&self) -> u8;
}

struct LegacyValue;

#[allow(deprecated)]
impl Legacy for LegacyValue {
    fn value(&self) -> u8 {
        17
    }
}

struct LegacyHolder<T>(T);

#[ergonomics::method]
#[allow(deprecated)]
fn legacy_value<T: Legacy>(owner: &LegacyHolder<T>) -> u8 {
    owner.0.value()
}

#[test]
fn authored_lint_policy_covers_a_promoted_owner_bound() {
    let owner = LegacyHolder(LegacyValue);
    assert_eq!(owner.legacy_value(), 17);
    assert_eq!(legacy_value(&owner), 17);
}

trait Source<Input> {
    type Item;
    fn produce(&self, input: Input) -> Self::Item;
}

impl Source<u8> for Codec {
    type Item = String;

    fn produce(&self, input: u8) -> Self::Item {
        format!("{}:{input}", self.0)
    }
}

impl Source<&str> for Codec {
    type Item = Vec<u8>;

    fn produce(&self, input: &str) -> Self::Item {
        input.as_bytes().to_vec()
    }
}

#[ergonomics::method]
fn duplicate<T, Input>(
    owner: &Owned<T>,
    input: Input,
) -> (<T as Source<Input>>::Item, <T as Source<Input>>::Item)
where
    T: Source<Input>,
    <T as Source<Input>>::Item: Clone,
{
    let item = owner.0.produce(input);
    (item.clone(), item)
}

#[test]
fn qualified_projection_bound_keeps_its_visible_method_dependency() {
    let owner = Owned(Codec(String::from("item")));
    let strings = owner.duplicate::<u8>(7);
    assert_eq!(strings, (String::from("item:7"), String::from("item:7")));
    assert_eq!(strings, duplicate(&owner, 7_u8));
    let bytes = owner.duplicate::<&str>("ready");
    assert_eq!(bytes, (b"ready".to_vec(), b"ready".to_vec()));
    assert_eq!(bytes, duplicate(&owner, "ready"));
}

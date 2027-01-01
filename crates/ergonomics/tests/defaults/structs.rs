use super::{NoDefault, Schema, TextSchema};
use std::marker::PhantomData;
use std::time::Duration;

#[derive(ergonomics::Default)]
struct Options {
    #[default(3)]
    attempts: u8,
    #[default(Duration::from_millis(150))]
    delay: Duration,
    #[default(String::from("audit.events"))]
    topic: String,
    enabled: bool,
    label: Option<NoDefault>,
    #[default(NoDefault(42))]
    token: NoDefault,
}

#[test]
fn explicit_field_values_and_ordinary_field_defaults_form_one_value() {
    let options = Options::default();
    assert_eq!(options.attempts, 3);
    assert_eq!(options.delay, Duration::from_millis(150));
    assert_eq!(options.topic, "audit.events");
    assert!(!options.enabled);
    assert!(options.label.is_none());
    assert_eq!(options.token.0, 42);
}

#[derive(ergonomics::Default)]
struct TypedOptions<Tag> {
    tag: PhantomData<Tag>,
    value: Option<Tag>,
    values: Vec<Tag>,
}

struct Container<T> {
    count: u16,
    _tag: PhantomData<T>,
}

impl<T> Default for Container<T> {
    fn default() -> Self {
        Self {
            count: 17,
            _tag: PhantomData,
        }
    }
}

#[derive(ergonomics::Default)]
struct Wrapped<T>(Container<T>);

#[derive(ergonomics::Default)]
struct Projected<S: Schema>(S::Item);

#[test]
fn complete_marker_option_container_and_projection_types_determine_bounds() {
    let options = TypedOptions::<NoDefault>::default();
    let _: PhantomData<NoDefault> = options.tag;
    assert!(options.value.is_none());
    assert!(options.values.is_empty());
    assert_eq!(Wrapped::<NoDefault>::default().0.count, 17);
    assert!(Projected::<TextSchema>::default().0.is_empty());
}

fn no_value<T>() -> Option<T> {
    None
}

#[derive(ergonomics::Default)]
struct Factory<T>(#[default(no_value::<T>)] fn() -> Option<T>);

#[test]
fn explicit_values_do_not_need_the_field_or_parameter_to_implement_default() {
    let callback = Factory::<NoDefault>::default();
    assert!((callback.0)().is_none());
    assert_eq!(Options::default().token.0, 42);
}

#[derive(ergonomics::Default)]
struct Borrowed<'a, T: ?Sized, const N: usize>
where
    T: 'a,
{
    #[default("audit.events")]
    name: &'a str,
    #[default([N as u8; N])]
    bytes: [u8; N],
    value: Option<&'a T>,
}

#[test]
fn borrowed_values_and_const_arrays_retain_lifetimes_and_const_parameters() {
    let options = Borrowed::<str, 37>::default();
    assert_eq!(options.name, "audit.events");
    assert_eq!(options.bytes, [37; 37]);
    assert!(options.value.is_none());
}

#[derive(ergonomics::Default)]
struct Unit;

#[derive(ergonomics::Default)]
struct EmptyTuple();

#[derive(ergonomics::Default)]
struct EmptyNamed {}

#[derive(ergonomics::Default)]
struct Tuple(
    #[default(7)] u16,
    String,
    #[default(NoDefault(9))] NoDefault,
);

#[test]
fn tuple_unit_and_empty_structs_keep_their_original_shapes() {
    fn generic_default<T: Default>() -> T {
        T::default()
    }
    let Unit = generic_default();
    let EmptyTuple() = EmptyTuple::default();
    let EmptyNamed {} = EmptyNamed::default();
    let Tuple(number, text, token) = Tuple::default();
    assert_eq!(number, 7);
    assert!(text.is_empty());
    assert_eq!(token.0, 9);
}

struct Field(u8);

impl Field {
    fn default() -> Self {
        Self(99)
    }
}

impl Default for Field {
    fn default() -> Self {
        Self(7)
    }
}

#[derive(ergonomics::Default)]
struct UsesTrait(Field);

#[test]
fn unannotated_fields_call_the_actual_default_trait_not_an_inherent_method() {
    assert_eq!(Field::default().0, 99);
    assert_eq!(UsesTrait::default().0 .0, 7);
}

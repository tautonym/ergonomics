use std::marker::PhantomData;

struct NonDefault(u8);

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct Conditional<T> {
    #[builder(default)]
    value: T,
}

#[test]
fn supplying_a_trait_defaulted_slot_needs_no_default_bound() {
    let value = Conditional::builder().value(NonDefault(7)).build();
    assert_eq!(value.value.0, 7);
    assert_eq!(Conditional::<u8>::default().value, 0);
    assert_eq!(Conditional::<u8>::builder().build().value, 0);
}

trait Source {
    type Value;
    fn make() -> Self::Value;
}

struct Provider;

impl Source for Provider {
    type Value = NonDefault;

    fn make() -> Self::Value {
        NonDefault(23)
    }
}

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder, bound(P: Source))]
struct Associated<P: Source, const N: usize> {
    #[builder(default = Self::make())]
    value: P::Value,
    #[builder(default = [7; N])]
    bytes: [u8; N],
    #[builder(default)]
    marker: PhantomData<P>,
}

impl<P: Source, const N: usize> Associated<P, N> {
    fn make() -> P::Value {
        P::make()
    }
}

#[test]
fn generic_self_factories_and_complete_field_types_keep_precise_bounds() {
    let direct = Associated::<Provider, 3>::default();
    let built = Associated::<Provider, 3>::builder().build();
    assert_eq!((direct.value.0, built.value.0), (23, 23));
    assert_eq!(direct.bytes, [7, 7, 7]);
    assert_eq!(built.bytes, [7, 7, 7]);
}

trait Enabled {}
struct Disabled;

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder, bound(T: Enabled))]
struct Override<T> {
    #[builder(default = 31)]
    value: u8,
    #[builder(default)]
    marker: PhantomData<T>,
}

#[test]
fn default_bound_overrides_do_not_constrain_builder_completion() {
    let built = Override::<Disabled>::builder().build();
    assert_eq!(built.value, 31);
}

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder, bound())]
struct Borrowed<'a, T: ?Sized> {
    #[builder(default)]
    value: Option<&'a T>,
}

#[test]
fn borrowed_unsized_referents_need_no_additional_default_or_lifetime_bound() {
    let direct: Borrowed<'_, str> = Borrowed::default();
    assert!(direct.value.is_none());
    let name = String::from("borrowed");
    let supplied = Borrowed::builder().value(name.as_str()).build();
    assert_eq!(supplied.value, Some("borrowed"));
}

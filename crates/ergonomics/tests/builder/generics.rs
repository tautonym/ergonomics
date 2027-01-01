use ergonomics::Builder;
use std::marker::PhantomData;

trait Number {
    fn number(&self) -> u32;
}

struct NoTraits(u32);

#[derive(Builder)]
struct GenericDefault<T> {
    #[builder(default)]
    value: T,
}

#[test]
fn a_supplied_generic_default_field_does_not_require_default() {
    let value = GenericDefault::builder().value(NoTraits(12)).build();
    assert_eq!(value.value.0, 12);
}

impl Number for NoTraits {
    fn number(&self) -> u32 {
        self.0
    }
}

#[derive(Builder)]
struct GenericRecord<'a, T, const N: usize>
where
    T: Number,
{
    borrowed: &'a str,
    value: T,
    #[builder(default = [7; N])]
    bytes: [u8; N],
    #[builder(default)]
    marker: PhantomData<fn() -> T>,
    extra: Option<T>,
}

#[test]
fn lifetimes_const_generics_and_where_clauses_are_preserved() {
    let text = String::from("borrowed locally");
    let value = GenericRecord::<NoTraits, 4>::builder()
        .borrowed(&text)
        .value(NoTraits(9))
        .build();
    assert_eq!(value.borrowed, text);
    assert_eq!(value.value.number(), 9);
    assert_eq!(value.bytes, [7; 4]);
    assert!(value.extra.is_none());
    assert_eq!(std::mem::size_of_val(&value.marker), 0);
}

trait Family {
    type Item;
}

struct ConcreteFamily;

impl Family for ConcreteFamily {
    type Item = NoTraits;
}

#[derive(Builder)]
struct Associated<F: Family> {
    item: F::Item,
    #[builder(default)]
    marker: PhantomData<F>,
}

#[test]
fn associated_field_types_do_not_acquire_unrequested_traits() {
    let value = Associated::<ConcreteFamily>::builder()
        .item(NoTraits(8))
        .build();
    assert_eq!(value.item.0, 8);
    assert_eq!(std::mem::size_of_val(&value.marker), 0);
}

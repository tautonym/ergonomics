use ergonomics::Access;
use std::marker::PhantomData;

trait Family {
    type Value: ?Sized;
}

struct Bytes;

impl Family for Bytes {
    type Value = [u8];
}

#[derive(Access, ergonomics::Clone, ergonomics::Copy)]
struct Associated<'a, F: Family, const N: usize> {
    #[get(copy, const_fn, receiver = self)]
    value: &'a F::Value,
    #[get(copy, const_fn)]
    tag: [u8; N],
    #[get(const_fn)]
    family: PhantomData<F>,
}

const ASSOCIATED: Associated<'static, Bytes, 2> = Associated {
    value: &[11, 13, 17],
    tag: [2, 3],
    family: PhantomData,
};
const VALUES: &[u8] = ASSOCIATED.value();
const TAG: [u8; 2] = ASSOCIATED.tag();

const fn associated_value<'a, F: Family, const N: usize>(
    value: Associated<'a, F, N>,
) -> &'a F::Value {
    value.value()
}

#[test]
fn associated_unsized_references_do_not_require_the_provider_to_be_copy() {
    assert_eq!(VALUES, &[11, 13, 17]);
    assert_eq!(TAG, [2, 3]);
    assert_eq!(associated_value(ASSOCIATED), VALUES);
    let marker: &PhantomData<Bytes> = ASSOCIATED.family();
    assert_eq!(*marker, PhantomData);
    // Bytes implements neither Copy nor Clone; its stored references do.
    let values = [19, 23];
    let owner = Associated::<Bytes, 0> {
        value: &values,
        tag: [],
        family: PhantomData,
    };
    assert!(std::ptr::eq(owner.value(), &values[..]));
    assert!(std::ptr::eq(owner.value(), associated_value(owner)));
}

#[derive(Clone, Copy, Access)]
struct Conditional<T> {
    #[get(const_fn)]
    payload: T,
    #[get(copy, const_fn, receiver = self)]
    id: u8,
}

const fn inspect_generic<T>(owner: &Conditional<T>) -> &T {
    owner.payload()
}

const ID: u8 = Conditional {
    payload: 5u8,
    id: 9,
}
.id();

#[derive(Access)]
struct Selected<T> {
    #[get(copy, const_fn)]
    copied: T,
    #[get(const_fn)]
    borrowed: T,
}

const COPIED: u8 = Selected {
    copied: 13,
    borrowed: 21,
}
.copied();

#[test]
fn field_and_owner_copy_requirements_remain_local_to_the_selected_method() {
    assert_eq!(ID, 9);
    let owner = Conditional {
        payload: String::from("non-Copy instantiation"),
        id: 4,
    };
    assert!(std::ptr::eq(inspect_generic(&owner), &owner.payload));
    assert_eq!(owner.id, 4);
    let copy = Conditional {
        payload: 8u16,
        id: 6,
    };
    assert_eq!(copy.id(), 6);
    assert_eq!(*copy.payload(), 8);

    // This owner has no Copy impl; only the selected field must be Copy.
    assert_eq!(COPIED, 13);
    let selective = Selected {
        copied: String::from("not copied"),
        borrowed: String::from("borrowed"),
    };
    assert!(std::ptr::eq(selective.borrowed(), &selective.borrowed));
    assert_eq!(selective.copied, "not copied");
}

#[derive(Access, ergonomics::Clone, ergonomics::Copy)]
struct Raw<'a, T: ?Sized>
where
    T: 'a,
{
    #[get(const_fn, copy, receiver = self, name = r#match)]
    r#type: &'a T,
}

const fn raw_value<'a, T: ?Sized>(owner: Raw<'a, T>) -> &'a T {
    owner.r#match()
}

#[test]
fn owned_reference_getters_keep_declared_lifetimes_and_raw_names() {
    let input = String::from("outlives the wrapper");
    let result = {
        let owner = Raw {
            r#type: input.as_str(),
        };
        raw_value(owner)
    };
    assert_eq!(result, input);
    assert_eq!(result.as_ptr(), input.as_ptr());
}

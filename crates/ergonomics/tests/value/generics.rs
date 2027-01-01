use super::{tracked, MoveOnly};
use ergonomics::Value;

#[derive(Value)]
#[value(try_from = Self::new, error = &'a str, as_ref(deref), into_inner)]
struct Borrowed<'a>(&'a str);

impl<'a> Borrowed<'a> {
    fn new(value: &'a str) -> Result<Self, &'a str> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            Err(value)
        } else {
            Ok(Self(trimmed))
        }
    }
}

#[test]
fn borrowed_checked_values_preserve_the_declared_input_and_error_lifetimes() {
    let text = String::from("  audit  ");
    let value = Borrowed::try_from(text.as_str()).expect("valid borrowed value");
    let view: &str = value.as_ref();
    assert_eq!(view, "audit");
    assert_eq!(view.as_ptr(), text[2..7].as_ptr());
    let extracted = value.into_inner();
    assert_eq!(extracted, &text[2..7]);

    let invalid = String::from("  ");
    let rejected = Borrowed::try_from(invalid.as_str())
        .err()
        .expect("blank value");
    assert_eq!(rejected.as_ptr(), invalid.as_ptr());
}

#[derive(Value)]
#[value(from, as_ref, into_inner)]
struct Fixed<'a, T, const N: usize>
where
    T: 'a,
{
    block: &'a [T; N],
}

#[test]
fn lifetimes_const_parameters_and_original_where_clauses_remain_usable() {
    let items = [tracked(b"first"), tracked(b"second")];
    let value = Fixed::from(&items);
    let reference: &&[MoveOnly; 2] = value.as_ref();
    assert!(std::ptr::eq(*reference, &items));
    let extracted = value.into_inner();
    assert!(std::ptr::eq(extracted, &items));
}

#[derive(Value)]
#[value(try_from = Self::new, error = Vec<T>, as_ref(deref), into_inner)]
struct NonEmpty<T>(Vec<T>);

impl<T> NonEmpty<T> {
    fn new(values: Vec<T>) -> Result<Self, Vec<T>> {
        if values.is_empty() {
            Err(values)
        } else {
            Ok(Self(values))
        }
    }
}

#[test]
fn checked_conversion_supports_nominal_generic_sources_without_payload_bounds() {
    let input = vec![tracked(b"one")];
    let address = input.as_ptr();
    let value = NonEmpty::try_from(input).ok().expect("nonempty collection");
    let borrowed: &[MoveOnly] = value.as_ref();
    assert_eq!(borrowed.as_ptr(), address);
    let extracted = value.into_inner();
    assert_eq!(extracted.as_ptr(), address);

    let empty: Vec<MoveOnly> = Vec::with_capacity(8);
    let address = empty.as_ptr();
    let capacity = empty.capacity();
    let rejected = NonEmpty::try_from(empty).err().expect("empty collection");
    assert_eq!(rejected.as_ptr(), address);
    assert_eq!(rejected.capacity(), capacity);
}

trait Representation {
    type Inner;
}

struct Selected;

impl Representation for Selected {
    type Inner = MoveOnly;
}

#[derive(Value)]
#[value(as_ref, into_inner)]
struct Associated<R: Representation> {
    inner: R::Inner,
}

#[test]
fn associated_inner_types_keep_their_actual_borrow_and_move_contracts() {
    let inner = tracked(b"associated");
    let address = inner.bytes.as_ptr();
    let value = Associated::<Selected> { inner };
    let borrowed: &MoveOnly = value.as_ref();
    assert_eq!(borrowed.bytes.as_ptr(), address);
    let extracted = value.into_inner();
    assert_eq!(extracted.bytes.as_ptr(), address);
}

trait Policy {
    type Error;
    fn empty() -> Self::Error;
}

struct PolicyItem;

impl Policy for PolicyItem {
    type Error = u32;

    fn empty() -> Self::Error {
        71
    }
}

#[derive(Value)]
#[value(try_from = Self::new, error = <P as Policy>::Error, into_inner)]
struct PolicyValues<P: Policy>(Vec<P>);

impl<P: Policy> PolicyValues<P> {
    fn new(values: Vec<P>) -> Result<Self, P::Error> {
        if values.is_empty() {
            Err(P::empty())
        } else {
            Ok(Self(values))
        }
    }
}

#[test]
fn associated_error_types_do_not_acquire_reporting_or_debug_requirements() {
    let error = PolicyValues::<PolicyItem>::try_from(Vec::new())
        .err()
        .expect("empty policy collection");
    assert_eq!(error, 71);
    let value = PolicyValues::try_from(vec![PolicyItem]).expect("policy collection");
    assert_eq!(value.into_inner().len(), 1);
}

#[derive(Value)]
#[value(from, as_ref, into_inner)]
struct Link(Option<Box<Self>>);

#[test]
fn recursive_self_field_types_remain_in_the_wrapper_scope() {
    let leaf = Link::from(None);
    let parent = Link::from(Some(Box::new(leaf)));
    let child: &Option<Box<Link>> = parent.as_ref();
    assert!(child.as_ref().expect("child").as_ref().as_ref().is_none());
    let child = parent.into_inner().expect("owned child");
    assert!(child.into_inner().is_none());
}

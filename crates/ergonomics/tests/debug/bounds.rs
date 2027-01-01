use std::fmt;
use std::marker::PhantomData;

pub struct NoDebug;

#[derive(ergonomics::Debug)]
pub struct Handle<T> {
    pub marker: PhantomData<T>,
    pub factory: fn() -> T,
}

#[test]
fn bounds_belong_to_complete_field_types() {
    let value = Handle {
        marker: PhantomData,
        factory: || NoDebug,
    };
    assert!(format!("{value:?}").starts_with("Handle { marker: PhantomData<"));
    let _: NoDebug = (value.factory)();
}

pub trait Schema {
    type Field;
}

pub struct Number;

impl Schema for Number {
    type Field = u16;
}

#[derive(ergonomics::Debug)]
pub struct Projected<S: Schema> {
    pub value: S::Field,
}

#[test]
fn associated_fields_do_not_require_the_owner_parameter_to_be_debug() {
    let value = Projected::<Number> { value: 42 };
    assert_eq!(format!("{value:?}"), "Projected { value: 42 }");
    assert_eq!(value.value, 42);
}

#[derive(ergonomics::Debug)]
#[debug(bound(T: fmt::Debug))]
pub enum Recursive<T> {
    Leaf(T),
    Link(Box<Self>),
}

#[derive(ergonomics::Debug)]
#[debug(bound())]
pub struct Chain {
    pub next: Option<Box<Self>>,
}

#[test]
fn explicit_and_empty_bound_overrides_support_recursion() {
    let value = Recursive::Link(Box::new(Recursive::Leaf(7)));
    assert_eq!(format!("{value:?}"), "Link(Leaf(7))");
    let Recursive::Link(child) = value else {
        panic!("link is retained")
    };
    assert!(matches!(*child, Recursive::Leaf(7)));
    let chain = Chain {
        next: Some(Box::new(Chain { next: None })),
    };
    assert_eq!(
        format!("{chain:?}"),
        "Chain { next: Some(Chain { next: None }) }"
    );
    assert!(chain.next.as_ref().unwrap().next.is_none());
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub struct Borrowed<'a, T: ?Sized, const N: usize>
where
    T: 'a,
{
    #[debug(show)]
    pub bytes: &'a [u8; N],
    #[debug(redact)]
    pub context: &'a T,
}

#[test]
fn lifetime_const_and_unsized_borrow_parameters_are_preserved() {
    let bytes = [1, 2, 3];
    let context = [NoDebug, NoDebug];
    let value: Borrowed<'_, [NoDebug], 3> = Borrowed {
        bytes: &bytes,
        context: &context,
    };
    assert_eq!(
        format!("{value:?}"),
        "Borrowed { bytes: [1, 2, 3], context: \"[redacted]\" }"
    );
    assert!(core::ptr::eq(value.context, &context[..]));
    assert!(core::ptr::eq(value.bytes, &bytes));
}

#[derive(ergonomics::Debug)]
pub struct Secret<T: ?Sized>(#[debug(redact)] pub T);

#[derive(ergonomics::Debug)]
pub struct Shown<T: ?Sized>(pub T);

#[test]
fn direct_unsized_tails_work_for_redacted_and_shown_fields() {
    let value = Secret([NoDebug, NoDebug]);
    let secret: &Secret<[NoDebug]> = &value;
    assert_eq!(format!("{secret:?}"), "Secret(\"[redacted]\")");
    assert_eq!(secret.0.len(), 2);

    let value = Shown([1_u8, 2]);
    let shown: &Shown<[u8]> = &value;
    assert_eq!(format!("{shown:?}"), "Shown([1, 2])");
}

pub struct Credential(pub String);

impl AsRef<str> for Credential {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[derive(ergonomics::Debug)]
#[debug(bound())]
pub struct Constrained<T: AsRef<str>> {
    #[debug(redact)]
    pub token: T,
}

#[test]
fn declaration_bounds_remain_with_empty_inference() {
    let value = Constrained {
        token: Credential("CANARY".into()),
    };
    assert_eq!(
        format!("{value:?}"),
        "Constrained { token: \"[redacted]\" }"
    );
    assert_eq!(value.token.as_ref(), "CANARY");
}

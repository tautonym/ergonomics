use super::bounds::Opaque;

#[derive(ergonomics::Debug)]
pub struct Associated<T> {
    #[debug(summary = Self::summarize)]
    pub items: Vec<T>,
}

impl<T> Associated<T> {
    fn summarize(value: &[T]) -> usize {
        value.len()
    }
}

#[test]
fn self_in_summary_paths_names_the_owner() {
    let value = Associated {
        items: vec![Opaque("one".into())],
    };
    assert_eq!(format!("{value:?}"), "Associated { items: 1 }");
    assert_eq!(Associated::<Opaque>::summarize(&value.items), 1);
}

pub trait Inspect<T: ?Sized> {
    fn inspect(value: &T) -> usize;
}

pub struct Inspector;

impl<T> Inspect<[T]> for Inspector {
    fn inspect(value: &[T]) -> usize {
        value.len()
    }
}

#[derive(ergonomics::Debug)]
pub struct Qualified<T> {
    #[debug(summary = <Inspector as Inspect<[T]>>::inspect)]
    pub items: Vec<T>,
}

#[test]
fn qualified_trait_paths_and_ordinary_borrow_coercions_work() {
    let value = Qualified {
        items: vec![Opaque("one".into()), Opaque("two".into())],
    };
    assert_eq!(format!("{value:?}"), "Qualified { items: 2 }");
    assert_eq!(<Inspector as Inspect<[Opaque]>>::inspect(&value.items), 2);
}

fn count<T, const N: usize>(_: &[T; N]) -> usize {
    N
}

#[derive(ergonomics::Debug)]
pub struct Generic<'a, T, const N: usize> {
    #[debug(skip)]
    pub context: &'a T,
    #[debug(summary = count::<T, N>)]
    pub values: [T; N],
}

#[test]
fn type_const_and_lifetime_parameters_keep_their_authored_scope() {
    let context = Opaque("context".into());
    let value = Generic {
        context: &context,
        values: [Opaque("one".into()), Opaque("two".into())],
    };
    assert_eq!(format!("{value:?}"), "Generic { values: 2, .. }");
    assert!(core::ptr::eq(value.context, &context));
    assert_eq!(count(&value.values), 2);
}

fn optional(value: &Option<Opaque>) -> bool {
    value.is_some()
}

#[derive(ergonomics::Debug)]
pub struct WholeField {
    #[debug(summary = optional)]
    pub value: Option<Opaque>,
}

#[test]
fn callbacks_receive_the_whole_field_including_option() {
    assert_eq!(
        format!("{:?}", WholeField { value: None }),
        "WholeField { value: false }"
    );
    let value = WholeField {
        value: Some(Opaque("present".into())),
    };
    assert_eq!(format!("{value:?}"), "WholeField { value: true }");
    assert!(optional(&value.value));
}

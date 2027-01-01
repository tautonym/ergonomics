use std::fmt::Display;

struct Store<'owner, T: ?Sized, const N: usize> {
    value: &'owner T,
}

#[ergonomics::builder]
impl<'owner, T: ?Sized, const N: usize> Store<'owner, T, N> {
    #[builder]
    fn convert<U>(&self, value: impl Into<U>) -> U {
        value.into()
    }

    #[builder]
    fn repeat<U, const M: usize>(&self, value: impl Into<U>) -> (U, [usize; M]) {
        (value.into(), [N; M])
    }

    #[builder]
    fn inspect(&self, inspect: impl FnOnce(&Self) -> usize) -> usize {
        inspect(self)
    }

    #[builder]
    fn render(&self, values: impl Iterator<Item: Display>) -> String {
        values.map(|value| value.to_string()).collect()
    }
}

#[test]
fn named_generics_keep_the_authored_entry_arity() {
    let store = Store::<str, 4> { value: "owner" };
    assert_eq!(store.convert_builder::<u16>().value(7_u8).call(), 7);
    let inferred: String = store.convert_builder().value("inferred").call();
    assert_eq!(inferred, "inferred");
    assert_eq!(store.value, "owner");
}

#[test]
fn named_type_and_const_arguments_do_not_include_anonymous_inputs() {
    let store = Store::<str, 4> { value: "owner" };
    assert_eq!(
        store.repeat_builder::<u16, 2>().value(7_u8).call(),
        (7, [4, 4])
    );
    let inferred: (String, [usize; 3]) = store.repeat_builder().value("text").call();
    assert_eq!(inferred, ("text".into(), [4, 4, 4]));
}

#[test]
fn self_inside_callback_bounds_uses_the_original_generic_owner() {
    let store = Store::<str, 4> { value: "owner" };
    assert_eq!(
        store
            .inspect_builder()
            .inspect(|owner| owner.value.len())
            .call(),
        5
    );
}

#[test]
fn associated_type_constraints_are_preserved_on_anonymous_inputs() {
    let store = Store::<str, 4> { value: "owner" };
    assert_eq!(
        store.render_builder().values([1, 2, 3].into_iter()).call(),
        "123"
    );
}

trait Policy {
    type Item;
}

struct Bucket<T>(T);
impl<T> Policy for Bucket<T> {
    type Item = T;
}

#[ergonomics::builder]
impl<T> Bucket<T> {
    #[builder]
    fn select(&self, value: impl Into<<Self as Policy>::Item>) -> T {
        value.into()
    }
}

#[test]
fn self_projections_in_associated_bounds_keep_the_owner_type() {
    let bucket = Bucket(9_u16);
    assert_eq!(bucket.select_builder().value(7_u8).call(), 7);
    assert_eq!(bucket.0, 9);
}

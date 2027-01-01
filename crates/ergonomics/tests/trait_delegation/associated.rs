use std::marker::PhantomData;

struct Opaque(u8);
struct Component<T>(T);

impl<T> Component<T> {
    fn view(&self) -> &T {
        &self.0
    }

    fn replace(&mut self, value: T) -> T {
        std::mem::replace(&mut self.0, value)
    }

    fn repeat<U: Default, const M: usize>(&self) -> [U; M] {
        std::array::from_fn(|_| U::default())
    }
}

trait Catalog<T> {
    type View<'a>
    where
        Self: 'a,
        T: 'a;
    fn view(&self) -> Self::View<'_>;
}

trait Replace {
    type Item;
    fn replace(&mut self, value: Self::Item) -> Self::Item;
}

trait Factory<'a, T, const N: usize> {
    const WIDTH: usize;
    fn repeat<U: Default, const M: usize>(&self) -> [U; M];
    fn marker(&self) -> PhantomData<&'a [T; N]>;
}

struct Handle<T>(Component<T>);

#[ergonomics::delegate(to = 0)]
impl<T> Catalog<T> for Handle<T> {
    type View<'a>
        = &'a T
    where
        Self: 'a,
        T: 'a;
    fn view(&self) -> Self::View<'_>;
}

#[ergonomics::delegate(to = 0)]
impl<T> Replace for Handle<T> {
    type Item = T;
    fn replace(&mut self, value: Self::Item) -> Self::Item;
}

#[ergonomics::delegate(to = 0)]
impl<'a, T: 'a, const N: usize> Factory<'a, T, N> for Handle<T> {
    const WIDTH: usize = N;
    fn repeat<U, const M: usize>(&self) -> [U; M]
    where
        U: Default;
    fn marker(&self) -> PhantomData<&'a [T; N]> {
        PhantomData
    }
}

#[test]
fn generic_associated_views_borrow_the_component_without_clone_bounds() {
    let handle = Handle(Component(Opaque(7)));
    let view = Catalog::view(&handle);
    assert_eq!(view.0, 7);
    assert!(std::ptr::eq(view, &handle.0 .0));
}

#[test]
fn authored_associated_types_control_input_and_output() {
    let mut handle = Handle(Component(String::from("before")));
    assert_eq!(handle.replace(String::from("after")), "before");
    assert_eq!(handle.view(), "after");
}

#[test]
fn trait_and_method_generics_stay_in_their_authored_scopes() {
    let handle = Handle(Component(Opaque(0)));
    assert_eq!(<Handle<Opaque> as Factory<'_, Opaque, 8>>::WIDTH, 8);
    assert_eq!(
        <Handle<Opaque> as Factory<'_, Opaque, 8>>::repeat::<u16, 3>(&handle),
        [0; 3]
    );
    let _: PhantomData<&[Opaque; 8]> = <Handle<Opaque> as Factory<'_, Opaque, 8>>::marker(&handle);
}

struct Storage<'a, T> {
    item: T,
    error: &'a str,
}

impl<T> Storage<'_, T> {
    fn lookup(&self, found: bool) -> Result<&T, &str> {
        if found {
            Ok(&self.item)
        } else {
            Err(self.error)
        }
    }
}

trait Lookup {
    type Item;
    fn lookup(&self, found: bool) -> Result<&Self::Item, &str>;
}

struct Borrowed<'a, T>(Storage<'a, T>);

#[ergonomics::delegate(to = 0)]
impl<T> Lookup for Borrowed<'_, T> {
    type Item = T;
    fn lookup(&self, found: bool) -> Result<&Self::Item, &str>;
}

#[test]
fn associated_results_keep_value_and_error_borrow_identity() {
    let reason = String::from("missing");
    let handle = Borrowed(Storage {
        item: Opaque(23),
        error: &reason,
    });
    assert_eq!(handle.lookup(true).unwrap().0, 23);
    assert!(std::ptr::eq(handle.lookup(true).unwrap(), &handle.0.item));
    let Err(error) = handle.lookup(false) else {
        panic!("expected the authored failure")
    };
    assert_eq!(error.as_ptr(), reason.as_ptr());
}

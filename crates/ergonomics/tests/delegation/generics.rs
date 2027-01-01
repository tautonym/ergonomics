struct Backend<'a, T> {
    value: &'a T,
}
impl<'a, T> Backend<'a, T> {
    fn value(&self) -> &'a T {
        self.value
    }
    fn choose<'b>(&self, value: &'b T) -> &'b T {
        value
    }
    fn make<U: Default, const N: usize>(&self) -> [U; N] {
        std::array::from_fn(|_| U::default())
    }
    fn convert(&self, value: impl Into<String>) -> String {
        value.into()
    }
}
struct Handle<'a, T> {
    inner: Backend<'a, T>,
}
#[ergonomics::delegate(to = inner)]
impl<'a, T> Handle<'a, T> {
    fn value(&self) -> &'a T;
    fn choose<'b>(&self, value: &'b T) -> &'b T;
    fn make<U, const N: usize>(&self) -> [U; N]
    where
        U: Default;
    fn convert(&self, value: impl Into<String>) -> String;
}

struct NotClone(u8);
#[test]
fn owner_lifetimes_and_input_lifetimes_remain_independent() {
    let stored = NotClone(3);
    let other = NotClone(4);
    let handle = Handle {
        inner: Backend { value: &stored },
    };
    assert!(std::ptr::eq(handle.value(), &stored));
    assert!(std::ptr::eq(handle.choose(&other), &other));
    assert_eq!(handle.value().0, 3);
}

#[test]
fn output_only_type_and_const_generics_forward_explicitly() {
    let value = 5;
    let handle = Handle {
        inner: Backend { value: &value },
    };
    assert_eq!(handle.make::<u16, 3>(), [0; 3]);
    let name = String::from("worker");
    let address = name.as_ptr();
    let converted = handle.convert(name);
    assert_eq!(converted.as_ptr(), address);
}

struct Collection {
    values: Vec<u8>,
}
impl Collection {
    fn values<'a>(&'a self) -> impl DoubleEndedIterator<Item = &'a u8> + use<'a> {
        self.values.iter()
    }
}
struct View {
    inner: Collection,
}
#[ergonomics::delegate(to = inner)]
impl View {
    fn values<'a>(&'a self) -> impl DoubleEndedIterator<Item = &'a u8> + use<'a>;
}

#[test]
fn precise_capture_and_opaque_iterator_bounds_keep_the_original_scope() {
    let view = View {
        inner: Collection {
            values: vec![2, 4, 6],
        },
    };
    let mut values = view.values();
    assert_eq!(values.next(), Some(&2));
    assert_eq!(values.next_back(), Some(&6));
}

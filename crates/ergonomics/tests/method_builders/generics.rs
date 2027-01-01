use super::support::ready;
use std::future::Future;

struct Store<'data, T: ?Sized, const MAX: usize> {
    data: &'data T,
}

#[ergonomics::builder]
impl<'data, T: AsRef<[u8]> + ?Sized, const MAX: usize> Store<'data, T, MAX> {
    #[builder]
    fn prefix(&self, #[builder(default = MAX)] limit: usize) -> &[u8] {
        let data = self.data.as_ref();
        &data[..limit.min(data.len())]
    }

    #[builder]
    fn map<U, F>(&self, value: U, mut mapper: F) -> usize
    where
        F: FnMut(U) -> usize,
    {
        mapper(value).min(MAX)
    }

    #[builder]
    fn repeat<U: Default, const N: usize>(&self) -> [U; N] {
        std::array::from_fn(|_| U::default())
    }

    #[builder]
    fn defaulted<U>(&self, #[builder(default)] value: U) -> U {
        value
    }

    #[builder]
    async fn resolve<F, U>(&self, future: F) -> U
    where
        F: Future<Output = U>,
    {
        future.await
    }

    #[builder]
    fn with_input<'input, U>(&self, input: &'input U) -> (&'data T, &'input U) {
        (self.data, input)
    }
}

#[test]
fn owner_and_method_generics_have_separate_inference_and_turbofish() {
    let bytes = [1, 2, 3, 4];
    let store = Store::<[u8], 3> { data: &bytes };
    assert_eq!(store.prefix_builder().call(), [1, 2, 3]);
    assert_eq!(
        store
            .map_builder()
            .mapper(|text: String| text.len())
            .value(String::from("four"))
            .call(),
        3
    );
    assert_eq!(store.repeat_builder::<u16, 2>().call(), [0_u16; 2]);
    let repeated: [u8; 3] = store.repeat_builder().call();
    assert_eq!(repeated, [0; 3]);
}

#[test]
fn omission_bounds_do_not_leak_onto_supplied_method_inputs() {
    struct NoDefault(u8);
    let store = Store::<[u8], 8> { data: b"bytes" };
    assert_eq!(store.defaulted_builder().value(NoDefault(7)).call().0, 7);
    let omitted: u32 = store.defaulted_builder().call();
    assert_eq!(omitted, 0);
}

#[test]
fn returned_data_and_method_input_keep_their_own_lifetimes() {
    let bytes = [2, 4];
    let input = String::from("input");
    let result = {
        let store = Store::<[u8], 8> { data: &bytes };
        store.with_input_builder().input(&input).call()
    };
    assert!(std::ptr::eq(result.0, &bytes[..]));
    assert!(std::ptr::eq(result.1, &input));
}

#[test]
fn async_method_generics_accept_native_unboxed_futures() {
    let store = Store::<[u8], 8> { data: b"bytes" };
    let future = store
        .resolve_builder()
        .future(std::future::ready(String::from("ready")))
        .call();
    assert_eq!(ready(future), "ready");
}

trait Policy {
    type Item;
    const LIMIT: usize;
}
struct Bucket<T>(T);
impl<T> Policy for Bucket<T> {
    type Item = T;
    const LIMIT: usize = 6;
}

#[ergonomics::builder]
impl<T> Bucket<T>
where
    Self: Policy<Item = T>,
{
    #[builder]
    fn pair(
        &self,
        other: <Self as Policy>::Item,
        #[builder(default = Self::LIMIT)] limit: usize,
    ) -> (T, usize) {
        (other, limit)
    }
}

#[test]
fn self_projections_bounds_and_associated_defaults_use_the_owner() {
    let owner = Bucket(String::from("original"));
    assert_eq!(
        owner.pair_builder().other(String::from("other")).call(),
        (String::from("other"), 6)
    );
    assert_eq!(owner.0, "original");
}

mod model {
    pub struct Values<T>(pub T);
}

#[ergonomics::builder]
impl<T> model::Values<Vec<T>> {
    #[builder]
    fn append(mut self, value: T) -> Self {
        self.0.push(value);
        self
    }
}

#[test]
fn qualified_and_specialized_owner_paths_are_preserved() {
    struct NoClone(u8);
    let value = model::Values(vec![NoClone(1)])
        .append_builder()
        .value(NoClone(2))
        .call();
    assert_eq!((value.0[0].0, value.0[1].0), (1, 2));
}

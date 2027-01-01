use super::support::{finish, SuspendOnce};

#[ergonomics::extension(MappingExt)]
impl<T> Vec<T> {
    async fn map_owned<U>(self, convert: impl FnMut(T) -> U) -> Vec<U> {
        SuspendOnce::new().await;
        self.into_iter().map(convert).collect()
    }

    async fn singleton(value: T) -> Self
    where
        Self: Sized,
    {
        SuspendOnce::new().await;
        vec![value]
    }

    async fn inspect<R>(&self, inspect: impl for<'call> FnOnce(&'call [T]) -> R) -> R {
        SuspendOnce::new().await;
        inspect(self)
    }
}

struct NoTraits(u8);

#[test]
fn method_generics_and_mutable_callbacks_move_payloads_without_extra_bounds() {
    let values = vec![NoTraits(2), NoTraits(3)];
    let mut observed = Vec::new();
    let mapped = finish(values.map_owned(|value| {
        observed.push(value.0);
        u16::from(value.0) * 10
    }));
    assert_eq!(mapped, [20, 30]);
    assert_eq!(observed, [2, 3]);
}

#[test]
fn async_associated_function_constructs_a_foreign_generic_owner() {
    let values = finish(Vec::<NoTraits>::singleton(NoTraits(9)));
    assert_eq!(values.len(), 1);
    assert_eq!(values[0].0, 9);
}

#[test]
fn higher_ranked_callback_bounds_remain_available_after_suspension() {
    let values = vec![NoTraits(4), NoTraits(6)];
    let total = finish(values.inspect(|items| items.iter().map(|value| value.0).sum::<u8>()));
    assert_eq!(total, 10);
}

#[ergonomics::extension(ArrayExt)]
impl<const N: usize> [u8; N] {
    async fn resized<const M: usize>(&self, fill: u8) -> [u8; M] {
        SuspendOnce::new().await;
        std::array::from_fn(|index| self.get(index).copied().unwrap_or(fill))
    }
}

#[test]
fn owner_and_method_const_arguments_remain_separate() {
    let bytes = [2, 3, 4];
    assert_eq!(finish(bytes.resized::<5>(9)), [2, 3, 4, 9, 9]);
    assert_eq!(finish(ArrayExt::<3>::resized::<1>(&bytes, 0)), [2]);
}

#[ergonomics::extension(OrderedSliceExt)]
impl<T> [T]
where
    T: Ord,
{
    async fn earliest<'call>(&'call self) -> Option<&'call T>
    where
        T: 'call,
    {
        SuspendOnce::new().await;
        self.iter().min()
    }
}

#[test]
fn unsized_foreign_owner_retains_its_authored_where_clause() {
    let values = [7, 3, 9];
    let earliest = finish(values.as_slice().earliest()).unwrap();
    assert!(std::ptr::eq(earliest, &values[1]));
}

#[ergonomics::extension(IdentityExt)]
impl<T: ?Sized> T {
    async fn identical(&self, other: &Self) -> bool {
        SuspendOnce::new().await;
        std::ptr::eq(self, other)
    }
}

#[test]
fn blanket_async_group_does_not_add_sized_or_sync_requirements() {
    let bytes: &[u8] = &[1, 2, 3];
    assert!(finish(IdentityExt::<[u8]>::identical(bytes, bytes)));
    let value = std::cell::Cell::new(9);
    assert!(finish(value.identical(&value)));
}

trait Source {
    type Value;
    type Error;

    fn take(&mut self) -> Result<Self::Value, Self::Error>;
}

#[ergonomics::extension(SourceExt)]
impl<T> T
where
    T: Source,
{
    async fn receive(&mut self) -> Result<T::Value, T::Error> {
        SuspendOnce::new().await;
        self.take()
    }
}

struct Slot(Option<NoTraits>);

impl Source for Slot {
    type Value = NoTraits;
    type Error = NoTraits;

    fn take(&mut self) -> Result<Self::Value, Self::Error> {
        self.0.take().ok_or(NoTraits(41))
    }
}

#[test]
fn associated_result_types_retain_exact_values_without_extra_trait_bounds() {
    let mut source = Slot(Some(NoTraits(17)));
    let Ok(value) = finish(source.receive()) else {
        panic!("the first receive should succeed");
    };
    assert_eq!(value.0, 17);
    let Err(error) = finish(source.receive()) else {
        panic!("the second receive should fail");
    };
    assert_eq!(error.0, 41);
}

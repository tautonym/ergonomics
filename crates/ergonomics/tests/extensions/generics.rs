#[ergonomics::extension(MappingExt)]
impl<T> Vec<T> {
    fn map_owned<U>(self, convert: impl FnMut(T) -> U) -> Vec<U> {
        self.into_iter().map(convert).collect()
    }

    fn inspect<R>(&self, inspect: impl for<'a> FnOnce(&'a [T]) -> R) -> R {
        inspect(self)
    }

    fn repeat(value: T, count: usize) -> Self
    where
        T: Clone,
        Self: Sized,
    {
        vec![value; count]
    }
}

struct NoTraits(u8);

#[test]
fn method_generics_and_callbacks_do_not_require_the_payload_to_clone() {
    let input = vec![NoTraits(2), NoTraits(3)];
    assert_eq!(input.inspect(|items| items.len()), 2);
    let mut observed = Vec::new();
    let output = input.map_owned(|value| {
        observed.push(value.0);
        u16::from(value.0) * 10
    });
    assert_eq!(observed, [2, 3]);
    assert_eq!(output, [20, 30]);
    assert_eq!(Vec::<String>::repeat("owned".into(), 2), ["owned", "owned"]);
}

#[ergonomics::extension(ArrayExt)]
impl<const N: usize> [u8; N] {
    fn resized<const M: usize>(&self, fill: u8) -> [u8; M] {
        std::array::from_fn(|index| self.get(index).copied().unwrap_or(fill))
    }

    fn tagged<T>(&self, value: T, extra: impl Into<u16>) -> (T, usize, u16) {
        (value, N, extra.into())
    }

    fn produced<T>(&self) -> T
    where
        T: Default,
    {
        T::default()
    }
}

#[test]
fn owner_and_method_const_parameters_keep_their_separate_roles() {
    let bytes = [2, 3, 4];
    assert_eq!(bytes.resized::<5>(9), [2, 3, 4, 9, 9]);
    assert_eq!(ArrayExt::<3>::resized::<1>(&bytes, 0), [2]);
    assert_eq!(bytes.tagged("tag", 5_u8), ("tag", 3, 5));
    assert_eq!(bytes.produced::<String>(), "");
}

#[ergonomics::extension(OrderedSliceExt)]
impl<T> [T]
where
    T: Ord,
{
    fn earliest(&self) -> Option<&T> {
        self.iter().min()
    }
}

#[test]
fn owner_where_clauses_remain_required_and_useful() {
    let values = [7, 3, 9];
    assert_eq!(values.as_slice().earliest(), Some(&3));
}

#[ergonomics::extension(OptionalSequenceExt)]
impl<T> Option<Vec<T>> {
    fn collected(self) -> Vec<T> {
        self.unwrap_or_default()
    }
}

#[test]
fn specialized_foreign_owners_need_no_inferred_payload_default() {
    let empty: Vec<NoTraits> = None::<Vec<NoTraits>>.collected();
    assert!(empty.is_empty());
    let present = Some(vec![NoTraits(7)]).collected();
    assert_eq!(present[0].0, 7);
}

#[ergonomics::extension(IdentityExt)]
impl<T: ?Sized> T {
    fn identical(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

#[test]
fn explicit_blanket_groups_can_operate_on_unsized_values() {
    let text = String::from("identity");
    assert!(text.as_str().identical(text.as_str()));
    let bytes: &[u8] = &[1, 2, 3];
    assert!(IdentityExt::<[u8]>::identical(bytes, bytes));
}

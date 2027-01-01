mod sequences {
    #[ergonomics::extension(pub SequenceExt)]
    impl<T> Vec<T> {
        fn count(&self) -> usize {
            self.len()
        }

        fn append_one(&mut self, value: T) {
            self.push(value);
        }

        fn into_values(self) -> Self
        where
            Self: Sized,
        {
            self
        }
    }
}

use sequences::SequenceExt;

#[test]
fn one_import_exposes_the_group_with_exact_receiver_types() {
    let count: fn(&Vec<u8>) -> usize = SequenceExt::<u8>::count;
    let append: fn(&mut Vec<u8>, u8) = SequenceExt::<u8>::append_one;
    let finish: fn(Vec<u8>) -> Vec<u8> = SequenceExt::<u8>::into_values;
    let mut values = vec![1];
    append(&mut values, 2);
    values.append_one(3);
    assert_eq!(count(&values), values.count());
    assert_eq!(finish(values), [1, 2, 3]);
    assert_eq!(vec![4, 5].into_values(), [4, 5]);
}

#[test]
fn shared_and_mutable_members_remain_available_through_trait_objects() {
    let mut values = vec![1, 2];
    let operations: &mut dyn SequenceExt<u8> = &mut values;
    operations.append_one(3);
    assert_eq!(operations.count(), 3);
    let shared: &dyn SequenceExt<u8> = &values;
    assert_eq!(shared.count(), 3);
}

impl<T> SequenceExt<T> for std::collections::VecDeque<T> {
    fn count(&self) -> usize {
        self.len()
    }

    fn append_one(&mut self, value: T) {
        self.push_back(value);
    }

    fn into_values(self) -> Self
    where
        Self: Sized,
    {
        self
    }
}

#[test]
fn the_generated_trait_remains_open_to_ordinary_rust_implementations() {
    let mut deque = std::collections::VecDeque::new();
    deque.append_one(7);
    assert_eq!(deque.count(), 1);
    assert_eq!(deque.into_values().front(), Some(&7));
}

#[derive(Default)]
struct Counter {
    value: u32,
}

#[ergonomics::extension(CounterExt)]
impl Counter {
    fn from_value(value: u32) -> Self
    where
        Self: Sized,
    {
        Self { value }
    }

    fn plus(self, amount: u32) -> Self
    where
        Self: Sized,
    {
        Self::from_value(self.value + amount)
    }

    fn same_value(&self, other: &Self) -> bool {
        self.value == other.value
    }

    fn reset(&self) -> Self
    where
        Self: Default,
    {
        Self::default()
    }
}

#[test]
fn associated_construction_and_self_keep_the_concrete_implementation_owner() {
    let create: fn(u32) -> Counter = CounterExt::from_value;
    let value = create(4).plus(3);
    assert!(value.same_value(&Counter::from_value(7)));
    assert!(value.reset().same_value(&Counter::default()));
}

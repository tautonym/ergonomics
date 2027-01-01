use std::cell::Cell;
use std::iter::FusedIterator;

struct Batch<T>(Vec<T>);

#[ergonomics::method]
fn into_items<T>(
    batch: Batch<T>,
) -> impl DoubleEndedIterator<Item = T> + ExactSizeIterator + FusedIterator {
    batch.0.into_iter()
}

struct NoTraits(String);

#[test]
fn owned_opaque_iterators_move_original_nonclone_payloads() {
    let first = String::from("first");
    let second = String::from("second");
    let pointers = [first.as_ptr(), second.as_ptr()];
    let mut items = Batch(vec![NoTraits(first), NoTraits(second)]).into_items();
    assert_eq!(items.len(), 2);
    let second = items.next_back().unwrap();
    let first = items.next().unwrap();
    assert_eq!(second.0.as_ptr(), pointers[1]);
    assert_eq!(first.0.as_ptr(), pointers[0]);
    assert!(items.next().is_none());
    assert!(items.next_back().is_none());
}

#[test]
fn direct_free_calls_retain_the_same_advertised_iterator_capabilities() {
    let mut items = into_items(Batch(vec![4, 7, 9]));
    assert_eq!(items.len(), 3);
    assert_eq!(items.next_back(), Some(9));
    assert_eq!(items.collect::<Vec<_>>(), [4, 7]);
}

struct Counted {
    starts: Cell<usize>,
    visits: Cell<usize>,
    values: Vec<u8>,
}

#[ergonomics::method]
fn inspected(counted: &Counted) -> impl DoubleEndedIterator<Item = u8> + '_ {
    counted.starts.set(counted.starts.get() + 1);
    counted.values.iter().map(|value| {
        counted.visits.set(counted.visits.get() + 1);
        *value
    })
}

#[test]
fn the_function_runs_once_at_call_and_the_returned_iterator_remains_lazy() {
    let counted = Counted {
        starts: Cell::new(0),
        visits: Cell::new(0),
        values: vec![2, 3, 5],
    };
    let mut values = counted.inspected();
    assert_eq!(counted.starts.get(), 1);
    assert_eq!(counted.visits.get(), 0);
    assert_eq!(values.next_back(), Some(5));
    assert_eq!(counted.visits.get(), 1);
    drop(values);
    assert_eq!(counted.visits.get(), 1);
    assert_eq!(inspected(&counted).sum::<u8>(), 10);
    assert_eq!(counted.starts.get(), 2);
    assert_eq!(counted.visits.get(), 4);
}

#[ergonomics::method]
fn mapped<T, U>(
    batch: Batch<T>,
    convert: impl FnMut(T) -> U,
) -> impl DoubleEndedIterator<Item = U> {
    batch.0.into_iter().map(convert)
}

#[test]
fn argument_impl_trait_and_operation_type_parameters_remain_separate() {
    let mut seen = Vec::new();
    let output = Batch(vec![NoTraits("a".into()), NoTraits("bb".into())])
        .mapped(|value| {
            seen.push(value.0.len());
            value.0
        })
        .collect::<Vec<_>>();
    assert_eq!(seen, [1, 2]);
    assert_eq!(output, ["a", "bb"]);
}

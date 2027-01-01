use ergonomics_reference::batch_dispatch::{BatchError, BatchQueue};
use std::cell::Cell;

#[test]
fn direct_and_named_calls_commit_the_same_batch() {
    let mut direct = BatchQueue::new();
    let mut named = BatchQueue::new();
    let first = direct
        .append([1, 2], |value| format!("event-{value}"), 8)
        .unwrap();
    let second = named
        .append_builder::<u8>()
        .encode(|value| format!("event-{value}"))
        .items([1, 2])
        .call()
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(named.messages(), ["event-1", "event-2"]);
    assert_eq!(BatchQueue::DEFAULT_LIMIT, 8);
}

struct Started<'a>(&'a Cell<usize>);
impl IntoIterator for Started<'_> {
    type Item = u8;
    type IntoIter = std::array::IntoIter<u8, 2>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.set(self.0.get() + 1);
        [1, 2].into_iter()
    }
}

#[test]
fn zero_limit_precedes_iterator_creation_and_encoding() {
    let started = Cell::new(0);
    let encoded = Cell::new(0);
    let mut queue = BatchQueue::new();
    let result = queue
        .append_builder::<u8>()
        .items(Started(&started))
        .encode(|value| {
            encoded.set(encoded.get() + 1);
            value.to_string()
        })
        .limit(0)
        .call();
    assert_eq!(result.unwrap_err(), BatchError::ZeroLimit);
    assert_eq!((started.get(), encoded.get()), (0, 0));
    assert!(queue.is_empty());
}

#[test]
fn excess_item_is_detected_before_encoding_and_unbounded_input_stops() {
    let consumed = Cell::new(0);
    let encoded = Cell::new(0);
    let mut queue = BatchQueue::new();
    let result = queue
        .append_builder::<u8>()
        .items(std::iter::repeat_with(|| {
            consumed.set(consumed.get() + 1);
            1
        }))
        .encode(|value| {
            encoded.set(encoded.get() + 1);
            value.to_string()
        })
        .limit(2)
        .call();
    assert_eq!(result.unwrap_err(), BatchError::TooMany { limit: 2 });
    assert_eq!((consumed.get(), encoded.get()), (3, 2));
    assert!(queue.is_empty());
}

#[test]
fn failed_candidate_preserves_committed_messages_but_not_callback_effects() {
    let mut queue = BatchQueue::new();
    queue.append(["retained"], String::from, 8).unwrap();
    let encoded = Cell::new(0);
    let result = queue
        .append_builder::<u8>()
        .items([1, 2, 3])
        .encode(|value| {
            encoded.set(encoded.get() + 1);
            if value == 2 {
                String::from("  ")
            } else {
                value.to_string()
            }
        })
        .call();
    assert_eq!(result.unwrap_err(), BatchError::BlankMessage { index: 1 });
    assert_eq!(encoded.get(), 2);
    assert_eq!(queue.messages(), ["retained"]);
    let result = queue
        .append_builder::<u8>()
        .items([])
        .encode(|value| value.to_string())
        .call();
    assert_eq!(result.unwrap_err(), BatchError::EmptyBatch);
    assert_eq!(queue.messages(), ["retained"]);
}

#[test]
fn committed_strings_move_without_cloning_and_return_the_new_slice() {
    let mut queue = BatchQueue::new();
    queue.append(["retained"], String::from, 8).unwrap();
    let message = String::from("owned");
    let pointer = message.as_ptr();
    let appended = queue
        .append_builder::<String>()
        .items([message])
        .encode(|message| message)
        .call()
        .unwrap();
    assert_eq!(appended.len(), 1);
    assert_eq!(appended[0].as_ptr(), pointer);
    assert!(std::ptr::eq(appended.as_ptr(), &queue.messages()[1]));
    assert_eq!(queue.messages(), ["retained", "owned"]);
}

#[test]
fn abandoning_a_builder_does_not_start_iteration_or_encoding() {
    let started = Cell::new(0);
    let encoded = Cell::new(0);
    let mut queue = BatchQueue::new();
    drop(
        queue
            .append_builder::<u8>()
            .items(Started(&started))
            .encode(|value| {
                encoded.set(encoded.get() + 1);
                value.to_string()
            }),
    );
    assert_eq!((started.get(), encoded.get()), (0, 0));
    assert!(queue.is_empty());
    assert_eq!(queue.append(["next"], String::from, 8).unwrap(), ["next"]);
}

//! Borrowing scenarios.

use super::*;

struct MeasuredPayload {
    bytes: Vec<u8>,
    borrows: Cell<usize>,
}

impl AsRef<[u8]> for MeasuredPayload {
    fn as_ref(&self) -> &[u8] {
        self.borrows.set(self.borrows.get() + 1);
        &self.bytes
    }
}

#[test]
fn preparation_borrows_a_nonclone_payload_once_when_called() {
    let plan = plan(32, 64);
    let payload = MeasuredPayload {
        bytes: vec![1, 2, 3],
        borrows: Cell::new(0),
    };
    let pending = prepare_frame_builder().plan(&plan).payload(&payload);
    assert_eq!(payload.borrows.get(), 0);
    let frame = pending.call().unwrap();

    assert_eq!(payload.borrows.get(), 1);
    assert!(core::ptr::eq(frame.payload(), payload.bytes.as_slice()));
    assert_eq!(frame.payload(), [1, 2, 3]);
}

#[test]
fn abandoning_a_named_call_does_not_inspect_the_payload() {
    let plan = plan(32, 64);
    let payload = MeasuredPayload {
        bytes: vec![1, 2, 3],
        borrows: Cell::new(0),
    };
    {
        let _unfinished = prepare_frame_builder().plan(&plan).payload(&payload);
    }
    assert_eq!(payload.borrows.get(), 0);
    assert_eq!(payload.bytes, [1, 2, 3]);
}

#[test]
fn the_prepared_value_can_outlive_the_plan_it_was_checked_against() {
    let payload = vec![1, 2, 3];
    let frame = {
        let temporary_plan = plan(32, 64);
        prepare_frame_builder()
            .plan(&temporary_plan)
            .payload(payload.as_slice())
            .call()
            .unwrap()
    };

    assert_eq!(frame.endpoint(), endpoint());
    assert!(core::ptr::eq(frame.payload(), payload.as_slice()));
}

#[test]
fn optional_labels_are_borrowed_metadata_and_do_not_consume_capacity() {
    let plan = plan(20, 20);
    let label = String::from("an observer label longer than the available frame");
    let tagged = prepare_frame_builder()
        .plan(&plan)
        .payload(b"four")
        .label(label.as_str())
        .call()
        .unwrap();
    let untagged = prepare_frame_builder()
        .plan(&plan)
        .payload(b"four")
        .maybe_label(None)
        .call()
        .unwrap();

    assert_eq!(tagged.label(), Some(label.as_str()));
    assert!(core::ptr::eq(tagged.label().unwrap(), label.as_str()));
    assert_eq!(untagged.label(), None);
    assert_eq!(tagged.wire_bytes(), untagged.wire_bytes());
}

#[test]
fn rejection_retains_caller_payload_and_leaves_the_plan_unchanged() {
    let plan = plan(20, 40);
    let before = plan.options().clone();
    let mut payload = vec![1, 2, 3, 4, 5];
    assert!(matches!(
        prepare_frame_builder().plan(&plan).payload(&payload).call(),
        Err(FrameError::FrameTooLarge { .. })
    ));
    assert_eq!(plan.options(), &before);
    assert_eq!(payload, [1, 2, 3, 4, 5]);

    payload.truncate(4);
    let retry = prepare_frame_builder()
        .plan(&plan)
        .payload(&payload)
        .call()
        .unwrap();
    assert_eq!(retry.wire_bytes(), 20);
    assert_eq!(retry.payload(), [1, 2, 3, 4]);
}

#[test]
fn direct_and_named_calls_share_the_same_operation() {
    let plan = plan(32, 64);
    let direct = prepare_frame(&plan, b"hello", 8, Some("append")).unwrap();
    let named = prepare_frame_builder()
        .label("append")
        .queued_bytes(8)
        .payload(b"hello")
        .plan(&plan)
        .call()
        .unwrap();

    assert_eq!(named.endpoint(), direct.endpoint());
    assert_eq!(named.wire_bytes(), direct.wire_bytes());
    assert_eq!(named.buffered_bytes(), direct.buffered_bytes());
    assert_eq!(named.label(), direct.label());
    assert!(core::ptr::eq(named.payload(), direct.payload()));
}

//! Capacity scenarios.

use super::*;

#[test]
fn the_minimum_plan_can_hold_a_header_only_frame() {
    let plan = plan(FRAME_HEADER_BYTES, FRAME_HEADER_BYTES);
    let frame = prepare_frame_builder()
        .plan(&plan)
        .payload(&[])
        .call()
        .unwrap();

    assert!(frame.payload().is_empty());
    assert_eq!(frame.wire_bytes(), FRAME_HEADER_BYTES);
    assert_eq!(frame.buffered_bytes(), FRAME_HEADER_BYTES);
}

#[test]
fn frame_capacity_includes_the_header_and_accepts_its_exact_boundary() {
    let plan = plan(20, 40);
    let accepted = prepare_frame_builder()
        .plan(&plan)
        .payload(b"four")
        .call()
        .unwrap();
    assert_eq!(accepted.wire_bytes(), 20);

    let error = prepare_frame_builder()
        .plan(&plan)
        .payload(b"five!")
        .call()
        .unwrap_err();
    assert_eq!(
        error,
        FrameError::FrameTooLarge {
            actual: 21,
            maximum: 20,
        },
    );
}

#[test]
fn total_capacity_includes_already_queued_bytes() {
    let plan = plan(20, 40);
    let accepted = prepare_frame_builder()
        .plan(&plan)
        .payload(b"four")
        .queued_bytes(20)
        .call()
        .unwrap();
    assert_eq!(accepted.buffered_bytes(), 40);

    let error = prepare_frame_builder()
        .plan(&plan)
        .payload(b"four")
        .queued_bytes(21)
        .call()
        .unwrap_err();
    assert_eq!(
        error,
        FrameError::QueueFull {
            queued: 21,
            requested: 20,
            capacity: 40,
        },
    );
}

#[test]
fn byte_accounting_cannot_wrap_into_an_accepted_frame() {
    let plan = plan(32, 64);
    let error = prepare_frame_builder()
        .plan(&plan)
        .payload(b"data")
        .queued_bytes(usize::MAX)
        .call()
        .unwrap_err();
    assert_eq!(error, FrameError::LengthOverflow);
}

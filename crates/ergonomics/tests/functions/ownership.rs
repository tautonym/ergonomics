use super::MoveOnly;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[ergonomics::builder]
fn transfer(value: MoveOnly, accepted: bool) -> (MoveOnly, bool) {
    (value, accepted)
}

#[test]
fn values_move_through_calls_and_unfinished_builders_drop_them_once() {
    let drops = Arc::new(AtomicUsize::new(0));
    let unfinished = transfer_builder().value(MoveOnly {
        drops: Arc::clone(&drops),
    });
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(unfinished);
    assert_eq!(drops.load(Ordering::SeqCst), 1);

    let output = transfer_builder()
        .accepted(true)
        .value(MoveOnly {
            drops: Arc::clone(&drops),
        })
        .call();
    assert!(output.1);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    drop(output);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
}

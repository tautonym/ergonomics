use super::support::Tracked;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[ergonomics::builder]
fn consume(action: impl FnOnce() -> String, calls: Arc<AtomicUsize>) -> String {
    calls.fetch_add(1, Ordering::SeqCst);
    action()
}

#[test]
fn abandoned_builder_drops_captured_inputs_once_without_running_them() {
    let drops = Arc::new(AtomicUsize::new(0));
    let calls = Arc::new(AtomicUsize::new(0));
    let input = Tracked(drops.clone());
    let builder = consume_builder().calls(calls.clone()).action(move || {
        drop(input);
        String::from("called")
    });
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(builder);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn completion_moves_non_clone_inputs_and_runs_once() {
    let drops = Arc::new(AtomicUsize::new(0));
    let calls = Arc::new(AtomicUsize::new(0));
    let input = Tracked(drops.clone());
    let text = String::from("unique");
    let pointer = text.as_ptr();
    let output = consume_builder()
        .action(move || {
            drop(input);
            text
        })
        .calls(calls.clone())
        .call();
    assert_eq!(output.as_ptr(), pointer);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn missing_inputs_do_not_add_auto_trait_bounds_and_local_captures_work() {
    fn require_send_sync<T: Send + Sync>(_: &T) {}
    let missing = consume_builder();
    require_send_sync(&missing);
    let text = Rc::new(String::from("local"));
    let retained = text.clone();
    let result = missing
        .calls(Arc::new(AtomicUsize::new(0)))
        .action(move || text.to_string())
        .call();
    assert_eq!(result, "local");
    assert_eq!(Rc::strong_count(&retained), 1);
}

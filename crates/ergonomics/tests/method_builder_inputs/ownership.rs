use super::support::Tracked;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct Owner {
    token: Tracked,
    calls: Arc<AtomicUsize>,
}

#[ergonomics::builder]
impl Owner {
    #[builder]
    fn consume(self, action: impl FnOnce() -> String) -> String {
        self.calls.fetch_add(1, Ordering::SeqCst);
        drop(self.token);
        action()
    }
}

#[test]
fn abandoned_builder_drops_the_owner_and_captured_input_once() {
    let drops = Arc::new(AtomicUsize::new(0));
    let calls = Arc::new(AtomicUsize::new(0));
    let owner = Owner {
        token: Tracked(drops.clone()),
        calls: calls.clone(),
    };
    let input = Tracked(drops.clone());
    let builder = owner.consume_builder().action(move || {
        drop(input);
        String::from("called")
    });
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(builder);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn consuming_call_moves_non_clone_inputs_and_runs_once() {
    let drops = Arc::new(AtomicUsize::new(0));
    let calls = Arc::new(AtomicUsize::new(0));
    let owner = Owner {
        token: Tracked(drops.clone()),
        calls: calls.clone(),
    };
    let input = Tracked(drops.clone());
    let text = String::from("unique");
    let pointer = text.as_ptr();
    let output = owner
        .consume_builder()
        .action(move || {
            drop(input);
            text
        })
        .call();
    assert_eq!(output.as_ptr(), pointer);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn local_non_send_captures_are_supported_without_new_bounds() {
    let drops = Arc::new(AtomicUsize::new(0));
    let owner = Owner {
        token: Tracked(drops.clone()),
        calls: Arc::new(AtomicUsize::new(0)),
    };
    let text = Rc::new(String::from("local"));
    let retained = text.clone();
    let result = owner
        .consume_builder()
        .action(move || text.to_string())
        .call();
    assert_eq!(result, "local");
    assert_eq!(Rc::strong_count(&retained), 1);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

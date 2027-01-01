#[path = "pinned_task/support.rs"]
mod support;

use std::cell::Cell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use ergonomics_reference::pinned_task::PinnedTask;
use support::{cancel, complete, ManualTask, Payload, Pulse, Trace};

#[test]
fn polling_matches_handwritten_delegation_for_a_non_unpin_future() {
    let label = String::from("emails");
    for generated in [false, true] {
        let trace = Rc::new(Trace::default());
        let output = Box::new(String::from("delivered"));
        let address = &*output as *const String;
        let inner = Box::pin(Pulse::new(output, Rc::clone(&trace)));
        let result = if generated {
            let task = PinnedTask::from_pinned(&label, inner);
            assert_eq!(task.label().as_ptr(), label.as_ptr());
            complete(task, &trace)
        } else {
            let task = ManualTask::new(&label, inner);
            assert_eq!(task.label.as_ptr(), label.as_ptr());
            complete(task, &trace)
        };
        assert_eq!(&*result as *const String, address);
        assert_eq!(*result, "delivered");
    }
}

#[test]
fn owned_errors_return_unchanged_and_drop_only_with_the_caller() {
    for generated in [false, true] {
        let trace = Rc::new(Trace::default());
        let dropped = Rc::new(Cell::new(0));
        let error = Box::new(Payload(Rc::clone(&dropped)));
        let address = &*error as *const Payload;
        let inner = Box::pin(Pulse::new(Err::<(), _>(error), Rc::clone(&trace)));
        let result = if generated {
            complete(PinnedTask::from_pinned("failed", inner), &trace)
        } else {
            complete(ManualTask::new("failed", inner), &trace)
        };
        let error = result.expect_err("original error");
        assert_eq!(&*error as *const Payload, address);
        assert_eq!(dropped.get(), 0);
        drop(error);
        assert_eq!(dropped.get(), 1);
    }
}

#[test]
fn cancellation_before_polling_matches_handwritten_ownership() {
    cancellation(false);
}

#[test]
fn cancellation_after_pending_preserves_drop_and_wakeup_behavior() {
    cancellation(true);
}

fn cancellation(poll: bool) {
    for generated in [false, true] {
        let trace = Rc::new(Trace::default());
        let dropped = Rc::new(Cell::new(0));
        let inner = Box::pin(Pulse::new(Payload(Rc::clone(&dropped)), Rc::clone(&trace)));
        if generated {
            cancel(PinnedTask::from_pinned("pending", inner), &trace, poll);
        } else {
            cancel(ManualTask::new("pending", inner), &trace, poll);
        }
        assert_eq!(dropped.get(), 1);
    }
}

#[test]
fn borrowed_results_retain_the_original_lifetime_and_identity() {
    let value = String::from("borrowed output");
    let trace = Rc::new(Trace::default());
    let inner = Box::pin(Pulse::new(value.as_str(), Rc::clone(&trace)));
    let result = complete(PinnedTask::from_pinned(&value, inner), &trace);
    assert_eq!(result, value);
    assert_eq!(result.as_ptr(), value.as_ptr());
}

#[test]
fn caller_erased_futures_need_no_unpin_bound() {
    let trace = Rc::new(Trace::default());
    let inner: Pin<Box<dyn Future<Output = usize>>> = Box::pin(Pulse::new(42, Rc::clone(&trace)));
    let result = complete(PinnedTask::from_pinned("erased", inner), &trace);
    assert_eq!(result, 42);
}

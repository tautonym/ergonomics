use std::cell::RefCell;
use std::rc::Rc;

type Trace = Rc<RefCell<Vec<&'static str>>>;

struct Probe {
    label: &'static str,
    visits: u8,
    trace: Trace,
}

impl Drop for Probe {
    fn drop(&mut self) {
        self.trace.borrow_mut().push(self.label);
    }
}

struct Work {
    bytes: Vec<u8>,
    first: Probe,
    second: Probe,
}

fn probe(label: &'static str, trace: &Trace) -> Probe {
    Probe {
        label,
        visits: 0,
        trace: trace.clone(),
    }
}

fn work(trace: &Trace) -> Work {
    let mut bytes = Vec::with_capacity(16);
    bytes.extend([1, 2]);
    Work {
        bytes,
        first: probe("first", trace),
        second: probe("second", trace),
    }
}

#[ergonomics::method]
fn append(work: &mut Work, mut suffix: Vec<u8>) -> usize {
    work.bytes.append(&mut suffix);
    work.first.visits += 1;
    work.bytes.len()
}

#[ergonomics::method]
fn finish(mut work: Work, mut suffix: Vec<u8>, mut completion: Probe) -> Vec<u8> {
    work.bytes.append(&mut suffix);
    work.bytes.push(8);
    work.first.visits += 1;
    work.second.visits += 1;
    completion.visits += 1;
    work.bytes
}

#[ergonomics::method]
fn admit(work: Work, allow: bool) -> Result<Work, Work> {
    if allow {
        Ok(work)
    } else {
        Err(work)
    }
}

#[test]
fn mutation_keeps_owner_identity_and_mut_bindings_in_the_original_body() {
    let trace = Trace::default();
    let mut work = work(&trace);
    let pointer = work.bytes.as_ptr();
    assert_eq!(work.append(vec![3]), 3);
    assert_eq!(append(&mut work, vec![4, 5]), 5);
    assert_eq!(work.bytes, [1, 2, 3, 4, 5]);
    assert_eq!(work.bytes.as_ptr(), pointer);
    assert_eq!(work.first.visits, 2);
    assert!(trace.borrow().is_empty());
}

#[test]
fn consuming_calls_move_non_clone_storage_once_and_preserve_drop_order() {
    let direct_trace = Trace::default();
    let direct_work = work(&direct_trace);
    let direct_pointer = direct_work.bytes.as_ptr();
    let direct = finish(direct_work, vec![3], probe("completion", &direct_trace));
    assert_eq!(direct.as_ptr(), direct_pointer);
    assert_eq!(*direct_trace.borrow(), ["completion", "first", "second"]);

    let method_trace = Trace::default();
    let method_work = work(&method_trace);
    let method_pointer = method_work.bytes.as_ptr();
    let moved = method_work.finish(vec![3], probe("completion", &method_trace));
    assert_eq!(moved, direct);
    assert_eq!(moved.as_ptr(), method_pointer);
    assert_eq!(*method_trace.borrow(), *direct_trace.borrow());
}

#[test]
fn checked_consuming_calls_return_the_same_owner_on_both_result_branches() {
    let trace = Trace::default();
    let work = work(&trace);
    let pointer = work.bytes.as_ptr();
    let returned = match work.admit(false) {
        Ok(_) => panic!("denied work must be returned as an error"),
        Err(work) => work,
    };
    assert_eq!(returned.bytes.as_ptr(), pointer);
    let accepted = match admit(returned, true) {
        Ok(work) => work,
        Err(_) => panic!("allowed work must be accepted"),
    };
    assert_eq!(accepted.bytes.as_ptr(), pointer);
    assert!(trace.borrow().is_empty());
    drop(accepted);
    assert_eq!(*trace.borrow(), ["first", "second"]);
}

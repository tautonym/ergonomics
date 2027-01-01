use std::cell::RefCell;
use std::marker::PhantomPinned;
use std::pin::Pin;
use std::rc::Rc;

type Trace = Rc<RefCell<Vec<&'static str>>>;

struct Inner(Trace);
impl Inner {
    fn inspect(self: Pin<&Self>, value: usize) -> usize {
        self.0.borrow_mut().push("target");
        value
    }
}

struct Handle {
    inner: Pin<Box<Inner>>,
    trace: Trace,
    _pin: PhantomPinned,
}

#[ergonomics::delegate(to = self)]
impl Handle {
    fn project(self: Pin<&Self>) -> Pin<&Inner> {
        self.trace.borrow_mut().push("project");
        self.get_ref().inner.as_ref()
    }

    fn limit(&self) -> usize {
        self.trace.borrow_mut().push("argument");
        8
    }

    #[delegate(project = Self::project, args(self.limit()))]
    fn inspect(self: Pin<&Self>) -> usize;
}

#[test]
fn projection_precedes_mapping_and_replaces_a_same_name_owner_target() {
    let trace = Trace::default();
    let handle = Box::pin(Handle {
        inner: Box::pin(Inner(trace.clone())),
        trace: trace.clone(),
        _pin: PhantomPinned,
    });
    assert_eq!(handle.as_ref().inspect(), 8);
    assert_eq!(*trace.borrow(), ["project", "argument", "target"]);
}

struct Counter(usize);
impl Counter {
    fn add(self: Pin<&mut Self>, value: usize) {
        self.get_mut().0 += value;
    }
}
struct MutableHandle(Counter);

#[ergonomics::delegate(to = self)]
impl MutableHandle {
    fn project(self: Pin<&mut Self>) -> Pin<&mut Counter> {
        Pin::new(&mut self.get_mut().0)
    }

    #[delegate(project = Self::project, args(value + 1))]
    fn add(self: Pin<&mut Self>, value: usize);
}

#[test]
fn mutable_pinned_mapping_uses_the_authored_safe_projection() {
    let mut handle = MutableHandle(Counter(3));
    Pin::new(&mut handle).add(2);
    assert_eq!(handle.0 .0, 6);
}

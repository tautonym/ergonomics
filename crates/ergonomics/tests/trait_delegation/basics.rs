struct Component(u16);

impl Component {
    fn read(&self) -> u16 {
        self.0
    }

    fn increment(&mut self, amount: u16) -> u16 {
        self.0 += amount;
        self.0
    }

    fn finish(self) -> u16 {
        self.0
    }
}

trait Status {
    fn value(&self) -> u16;
    fn label(&self) -> &'static str;
    fn ready(&self) -> bool {
        self.value() > 0
    }
}

trait Counter {
    fn add(&mut self, amount: u16) -> u16;
}

trait Finish {
    fn finish(self) -> u16;
}

struct Handle {
    inner: Component,
    label: &'static str,
}

#[ergonomics::delegate(to = inner)]
impl Status for Handle {
    #[delegate(method = read)]
    fn value(&self) -> u16;

    fn label(&self) -> &'static str {
        self.label
    }
}

#[ergonomics::delegate(to = inner)]
impl Counter for Handle {
    #[delegate(method = increment)]
    fn add(&mut self, mut amount: u16) -> u16;
}

#[ergonomics::delegate(to = inner)]
impl Finish for Handle {
    fn finish(self) -> u16;
}

fn handle(value: u16) -> Handle {
    Handle {
        inner: Component(value),
        label: "worker",
    }
}

#[test]
fn component_does_not_need_the_wrappers_trait() {
    assert_eq!(Status::value(&handle(7)), 7);
}

#[test]
fn omitted_trait_defaults_run_against_the_wrapper() {
    assert!(handle(3).ready());
    assert!(!handle(0).ready());
}

#[test]
fn authored_method_bodies_keep_wrapper_state() {
    assert_eq!(handle(5).label(), "worker");
}

#[test]
fn object_safe_trait_methods_work_through_dynamic_dispatch() {
    let value = handle(12);
    let status: &dyn Status = &value;
    assert_eq!(status.value(), 12);
    assert_eq!(status.label(), "worker");
    assert!(status.ready());
}

#[test]
fn mutable_trait_methods_forward_once() {
    let mut value = handle(2);
    assert_eq!(Counter::add(&mut value, 5), 7);
    assert_eq!(value.value(), 7);
}

#[test]
fn consuming_trait_methods_move_the_component() {
    assert_eq!(Finish::finish(handle(19)), 19);
}

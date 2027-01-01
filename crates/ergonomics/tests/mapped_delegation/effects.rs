use std::cell::RefCell;
use std::rc::Rc;

type Trace = Rc<RefCell<Vec<&'static str>>>;

struct Unused(Trace);
impl Drop for Unused {
    fn drop(&mut self) {
        self.0.borrow_mut().push("drop");
    }
}

struct Adapter(Trace);

#[ergonomics::delegate(to = self)]
impl Adapter {
    fn mark(&self, label: &'static str, fail: bool) -> Result<usize, &'static str> {
        self.0.borrow_mut().push(label);
        if fail {
            Err("rejected")
        } else {
            Ok(self.0.borrow().len())
        }
    }

    fn combine(&self, first: usize, second: usize) -> Result<usize, &'static str> {
        self.0.borrow_mut().push("target");
        Ok(first * 10 + second)
    }

    #[delegate(
        method = combine,
        args(self.mark("first", fail)?, self.mark("second", false)?)
    )]
    fn run(&self, fail: bool, _unused: Unused) -> Result<usize, &'static str>;
}

#[test]
fn expressions_run_once_in_order_and_omitted_inputs_drop_after_the_call() {
    let trace = Trace::default();
    let adapter = Adapter(trace.clone());
    assert_eq!(adapter.run(false, Unused(trace.clone())), Ok(12));
    assert_eq!(*trace.borrow(), ["first", "second", "target", "drop"]);
}

#[test]
fn authored_question_mark_skips_later_expressions_and_the_target() {
    let trace = Trace::default();
    let adapter = Adapter(trace.clone());
    assert_eq!(adapter.run(true, Unused(trace.clone())), Err("rejected"));
    assert_eq!(*trace.borrow(), ["first", "drop"]);
}

struct Owned(String);

#[ergonomics::delegate(to = self)]
impl Owned {
    fn consume(self, suffix: String, prefix: &str) -> String {
        format!("{prefix}{}{suffix}", self.0)
    }

    #[delegate(method = consume, args(suffix, "before-"))]
    fn finish(self, suffix: String) -> String;
}

#[test]
fn owned_receiver_and_noncopy_input_move_through_an_adapted_call() {
    assert_eq!(
        Owned(String::from("value")).finish(String::from("-after")),
        "before-value-after"
    );
}

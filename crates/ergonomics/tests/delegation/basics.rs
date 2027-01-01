use std::cell::Cell;
use std::rc::Rc;

struct Backend {
    label: String,
    calls: Cell<usize>,
}

impl Backend {
    fn label(&self) -> &str {
        self.calls.set(self.calls.get() + 1);
        &self.label
    }

    fn replace(&mut self, value: String) -> String {
        self.calls.set(self.calls.get() + 1);
        std::mem::replace(&mut self.label, value)
    }

    fn echo(&self, value: Box<u8>) -> Box<u8> {
        value
    }

    fn reject(&self, error: Failure) -> Result<(), Failure> {
        Err(error)
    }

    fn into_label(self) -> String {
        self.label
    }
}

struct Failure(Box<u8>);
struct Dropped(Rc<Cell<usize>>);
impl Drop for Dropped {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

struct Handle {
    inner: Backend,
    _retained: Dropped,
}

#[ergonomics::delegate(to = inner)]
impl Handle {
    fn label(&self) -> &str;
    fn replace(&mut self, value: String) -> String;
    fn echo(&self, value: Box<u8>) -> Box<u8>;
    fn reject(&self, error: Failure) -> Result<(), Failure>;
    fn into_label(self) -> String;

    #[delegate(method = replace)]
    fn replace_and_finish(mut self, value: String) -> String;
}

fn handle() -> (Handle, Rc<Cell<usize>>) {
    let drops = Rc::new(Cell::new(0));
    (
        Handle {
            inner: Backend {
                label: String::from("original"),
                calls: Cell::new(0),
            },
            _retained: Dropped(drops.clone()),
        },
        drops,
    )
}

#[test]
fn shared_and_mutable_calls_preserve_storage_and_execute_once() {
    let (mut value, _) = handle();
    let address = value.inner.label.as_ptr();
    assert_eq!(value.label().as_ptr(), address);
    let replacement = String::from("replacement");
    let new_address = replacement.as_ptr();
    let original = value.replace(replacement);
    assert_eq!(original.as_ptr(), address);
    assert_eq!(value.inner.label.as_ptr(), new_address);
    assert_eq!(value.inner.calls.get(), 2);
}

#[test]
fn arguments_results_and_errors_move_without_added_traits_or_conversion() {
    let (value, _) = handle();
    let payload = Box::new(7);
    let address = std::ptr::from_ref(&*payload);
    assert_eq!(std::ptr::from_ref(&*value.echo(payload)), address);
    let error = Failure(Box::new(9));
    let address = std::ptr::from_ref(&*error.0);
    let Err(returned) = value.reject(error) else {
        panic!("must reject")
    };
    assert_eq!(std::ptr::from_ref(&*returned.0), address);
}

#[test]
fn consuming_calls_move_the_target_and_drop_unselected_fields_once() {
    let (value, drops) = handle();
    let address = value.inner.label.as_ptr();
    let label = value.into_label();
    assert_eq!(label.as_ptr(), address);
    assert_eq!(drops.get(), 1);
}

#[test]
fn authored_mut_self_permits_a_consuming_mutable_call() {
    let (value, drops) = handle();
    assert_eq!(value.replace_and_finish("next".into()), "original");
    assert_eq!(drops.get(), 1);
}

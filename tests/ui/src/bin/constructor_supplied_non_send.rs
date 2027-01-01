use std::rc::Rc;

struct Container<T>(Rc<T>);

#[ergonomics::builder]
impl<T> Container<T> {
    #[builder]
    fn new(value: Rc<T>) -> Self {
        Self(value)
    }
}

fn assert_send<T: Send>(_: T) {}

fn main() {
    let pending = Container::builder().value(Rc::new(1u8));
    assert_send(pending);
}

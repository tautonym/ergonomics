struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<T>(#[builder(default)] value: T) -> Self {
        let _ = value;
        Self
    }
}

fn assert_send<T: Send>(_: T) {}
fn main() {
    let pending = Case::builder().value(std::rc::Rc::new(3));
    assert_send(pending);
}

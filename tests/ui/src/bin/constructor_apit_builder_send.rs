use std::rc::Rc;
struct Case<T>(T);
#[ergonomics::builder]
impl<T> Case<T> {
    #[builder]
    fn new(value: impl Into<T>) -> Self {
        Self(value.into())
    }
}
fn send<T: Send>(_: T) {}
fn main() {
    send(Case::<Rc<u8>>::builder().value(Rc::new(1_u8)));
}

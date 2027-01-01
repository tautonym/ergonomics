use std::rc::Rc;
struct Value(Rc<u8>);
type Reply<T> = core::result::Result<T, ()>;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new(value: Rc<u8>) -> Reply<Self> {
        Ok(Self(value))
    }
}
fn require_send<T: Send>(_: T) {}
fn main() {
    require_send(Value::builder().value(Rc::new(1)));
}

struct Value;
type Reply<T, E> = core::result::Result<T, E>;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new<E: From<u8>>(value: u8) -> Reply<Self, E> {
        Err(E::from(value))
    }
}
fn main() {
    let _ = Value::builder().value(1).build();
}

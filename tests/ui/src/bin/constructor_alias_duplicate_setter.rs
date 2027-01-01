type Reply<T> = core::result::Result<T, ()>;
struct Value(u8);
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new(value: u8) -> Reply<Self> {
        Ok(Self(value))
    }
}
fn main() {
    let _ = Value::builder().value(1).value(2).build();
}

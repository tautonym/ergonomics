type Reply<T, E> = core::result::Result<T, E>;
struct Value;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new(value: u8) -> Reply<Self, impl core::fmt::Debug> {
        Err(value)
    }
}
fn main() {
    let _ = Value::builder().build();
}

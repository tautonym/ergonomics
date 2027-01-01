type Reply<T> = core::result::Result<T, ()>;
struct Value(String);
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new(value: impl Into<String>) -> Reply<Self> {
        Ok(Self(value.into()))
    }
}
fn main() {
    let _ = Value::builder().build();
}

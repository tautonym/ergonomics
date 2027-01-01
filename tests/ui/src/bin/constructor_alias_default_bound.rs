struct NotDefault;
struct Value(NotDefault);
type Reply<T> = core::result::Result<T, ()>;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new(#[builder(default)] value: NotDefault) -> Reply<Self> {
        Ok(Self(value))
    }
}
fn main() {
    let _ = Value::builder().build();
}

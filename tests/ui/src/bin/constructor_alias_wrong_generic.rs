struct Value<T>(T);
type Reply<T> = core::result::Result<Value<Vec<T>>, ()>;
#[ergonomics::builder]
impl<T> Value<T> {
    #[builder]
    fn new(value: T) -> Reply<T> {
        Ok(Value(vec![value]))
    }
}
fn main() {}

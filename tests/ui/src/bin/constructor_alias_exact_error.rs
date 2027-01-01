struct Value;
struct Failure;
type Reply<T> = core::result::Result<T, Failure>;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new() -> Reply<Self> {
        Err(Failure)
    }
}
fn main() {
    let _: core::result::Result<Value, ()> = Value::builder().build();
}

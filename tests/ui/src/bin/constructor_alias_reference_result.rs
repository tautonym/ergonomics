struct Value;
type Reply<T> = core::result::Result<T, ()>;
static RESULT: Reply<Value> = Ok(Value);
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new() -> &'static Reply<Self> {
        &RESULT
    }
}
fn main() {}

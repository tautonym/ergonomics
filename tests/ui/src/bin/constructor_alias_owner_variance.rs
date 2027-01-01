struct Value<'a>(&'a str);
type Reply = core::result::Result<Value<'static>, ()>;
#[ergonomics::builder]
impl<'a> Value<'a> {
    #[builder]
    fn new() -> Reply {
        Ok(Value("static"))
    }
}
fn main() {}

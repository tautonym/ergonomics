struct Value<'a>(&'a str);
type Reply<'a> = core::result::Result<Value<'a>, ()>;
#[ergonomics::builder]
impl<'a> Value<'a> {
    #[builder]
    fn new(value: &'a str) -> Reply<'a> {
        Ok(Self(value))
    }
}
fn main() {
    let output;
    {
        let input = String::from("short");
        output = Value::builder().value(input.as_str()).build().unwrap();
    }
    assert_eq!(output.0, "short");
}

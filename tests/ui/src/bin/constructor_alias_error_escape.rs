#[derive(Debug)]
struct Value;
type Reply<'a, T> = core::result::Result<T, &'a str>;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new<'a>(error: &'a str) -> Reply<'a, Self> {
        Err(error)
    }
}
fn main() {
    let output;
    {
        let error = String::from("short");
        output = Value::builder().error(error.as_str()).build().unwrap_err();
    }
    assert_eq!(output, "short");
}

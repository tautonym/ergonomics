struct Case;
struct Failure<'a>(&'a str);
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<'input, T: AsRef<str> + ?Sized>(value: &'input T) -> Result<Self, Failure<'input>> {
        Err(Failure(value.as_ref()))
    }
}

fn escaped() -> Result<Case, Failure<'static>> {
    let text = String::from("temporary");
    Case::builder().value(&text).build()
}
fn main() {
    let _ = escaped();
}

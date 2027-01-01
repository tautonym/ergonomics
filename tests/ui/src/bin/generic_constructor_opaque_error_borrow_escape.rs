struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<'input, T: AsRef<str> + ?Sized>(
        value: &'input T,
    ) -> Result<Self, impl std::fmt::Display + 'input> {
        Err(value.as_ref())
    }
}

fn escaped() -> impl std::fmt::Display {
    let text = String::from("temporary");
    Case::builder().value(&text).build().err().unwrap()
}
fn main() {
    let _ = escaped();
}

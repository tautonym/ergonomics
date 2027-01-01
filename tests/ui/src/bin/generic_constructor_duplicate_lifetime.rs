struct Case<'a>(&'a str);
#[ergonomics::builder]
impl<'a> Case<'a> {
    #[builder]
    fn new<'a>(value: &'a str) -> Self {
        Self(value)
    }
}
fn main() {}

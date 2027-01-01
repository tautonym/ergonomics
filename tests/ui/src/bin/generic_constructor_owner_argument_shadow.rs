struct Case<T>(T);
#[ergonomics::builder]
impl Case<String> {
    #[builder]
    fn new<String>() -> Self {
        Self(String::new())
    }
}
fn main() {}

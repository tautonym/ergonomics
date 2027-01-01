struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<T>(#[builder(required)] value: Option<T>) -> Self {
        let _ = value;
        Self
    }
}
fn main() {
    let _ = Case::builder::<u8>().build();
}

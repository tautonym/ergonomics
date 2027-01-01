struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<T: AsRef<str>>(value: T) -> Self {
        let _ = value;
        Self
    }
}
fn main() {
    let _ = Case::builder::<u8>().value(7).build();
}

struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<T>(value: T) -> Self {
        let _ = value;
        Self
    }
}
fn main() {
    let _ = Case::builder::<u8>().value(String::from("wrong"));
}

struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<T>(value: impl Into<T>) -> Self {
        let _ = value;
        Self
    }
}
fn main() {
    let _ = Case::builder::<u16>().build();
}

#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(value: impl AsRef<str>) -> Self {
        let _ = value;
        Self
    }
}
fn main() {
    let _ = Case::builder().value("first").value("second").build();
}

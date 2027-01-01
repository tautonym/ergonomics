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
    let builder = Case::builder().value("api");
    let _ = builder.build();
    let _ = builder.build();
}

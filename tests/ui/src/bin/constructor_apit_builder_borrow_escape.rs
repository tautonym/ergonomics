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
    let builder = {
        let text = String::from("borrowed");
        Case::builder().value(text.as_str())
    };
    let _ = builder.build();
}

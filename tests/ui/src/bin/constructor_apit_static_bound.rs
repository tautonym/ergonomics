#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(value: impl AsRef<str> + 'static) -> Self {
        let _ = value;
        Self
    }
}
fn main() {
    let text = String::from("borrowed");
    let _ = Case::builder().value(text.as_str()).build();
}

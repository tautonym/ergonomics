#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(#[builder(into)] value: impl AsRef<str>) -> Self {
        let _ = value;
        Self
    }
}
fn main() {}

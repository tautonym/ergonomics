#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(value: impl Iterator<Item = hidden!()>) -> Self {
        let _ = value;
        Self
    }
}
fn main() {}

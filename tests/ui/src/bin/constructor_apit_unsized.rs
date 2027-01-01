#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(value: impl std::fmt::Display + ?Sized) -> Self {
        let _ = value;
        Self
    }
}
fn main() {}

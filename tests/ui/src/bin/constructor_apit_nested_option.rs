#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(value: Option<impl std::fmt::Display>) -> Self {
        let _ = value;
        Self
    }
}
fn main() {}

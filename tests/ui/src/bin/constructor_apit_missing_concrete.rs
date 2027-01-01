#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(value: impl AsRef<str>, port: u16) -> Self {
        let _ = (value, port);
        Self
    }
}
fn main() {
    let _ = Case::builder().value("api").build();
}

#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(measure: impl Fn(u8) -> usize) -> Self {
        let _ = measure;
        Self
    }
}
fn main() {
    let _ = Case::builder().measure(|_: &str| 1).build();
}

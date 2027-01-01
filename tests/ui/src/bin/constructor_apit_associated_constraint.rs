#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(values: impl Iterator<Item: std::fmt::Display>) -> Self {
        let _ = values;
        Self
    }
}
fn main() {
    let _ = Case::builder().values([[1_u8]].into_iter()).build();
}

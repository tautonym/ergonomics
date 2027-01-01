#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(values: impl IntoIterator<Item = u8>) -> Self {
        let _ = values;
        Self
    }
}
fn main() {
    let _ = Case::builder().values([1_u16]).build();
}

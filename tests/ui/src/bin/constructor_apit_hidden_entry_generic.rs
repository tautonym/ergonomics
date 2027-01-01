#![allow(dead_code)]
struct Case<T>(T);
#[ergonomics::builder]
impl<T> Case<T> {
    #[builder]
    fn new(value: impl Into<T>) -> Self {
        Self(value.into())
    }
}
fn main() {
    let _ = Case::<u16>::builder::<u8>().value(1_u8).build();
}

#![allow(dead_code)]
struct NoClone;
struct Case<T: Clone>(T);
#[ergonomics::builder]
impl<T: Clone> Case<T> {
    #[builder]
    fn new(value: impl Into<T>) -> Self {
        Self(value.into())
    }
}
fn main() {
    let _ = Case::<NoClone>::builder().value(NoClone).build();
}

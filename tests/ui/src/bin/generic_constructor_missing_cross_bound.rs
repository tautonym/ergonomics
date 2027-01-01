struct Case<T>(T);
#[ergonomics::builder]
impl<T> Case<T> {
    #[builder]
    fn new<U: Into<T>>(value: U) -> Self {
        Self(value.into())
    }
}
fn main() {
    let _ = Case::<String>::builder::<u32>().value(7).build();
}

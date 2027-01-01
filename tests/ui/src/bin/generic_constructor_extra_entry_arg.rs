struct Case<T>(std::marker::PhantomData<T>);
#[ergonomics::builder]
impl<T> Case<T> {
    #[builder]
    fn new<U>(value: U) -> Self {
        let _ = value;
        Self(std::marker::PhantomData)
    }
}
fn main() {
    let _ = Case::<u8>::builder::<u8, u16>();
}

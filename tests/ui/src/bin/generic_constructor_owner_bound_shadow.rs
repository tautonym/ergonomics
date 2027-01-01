struct Case<T>(core::marker::PhantomData<T>);
#[ergonomics::builder]
impl<T: AsRef<str>> Case<T> {
    #[builder]
    fn new<AsRef>() -> Self {
        Self(core::marker::PhantomData)
    }
}
fn main() {}

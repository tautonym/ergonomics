struct Case<T>(T);
#[ergonomics::builder]
impl<T> Case<T> {
    #[builder]
    fn new<T>(value: T) -> Self {
        Self(value)
    }
}
fn main() {}

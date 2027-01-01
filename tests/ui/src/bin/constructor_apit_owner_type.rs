struct Case<T>(T);
#[ergonomics::builder]
impl Case<impl std::fmt::Display> {
    #[builder]
    fn new(value: impl std::fmt::Display) -> Self {
        Self(value)
    }
}
fn main() {}

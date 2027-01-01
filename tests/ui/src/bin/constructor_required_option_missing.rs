struct Container<T>(Option<T>);

#[ergonomics::builder]
impl<T> Container<T> {
    #[builder]
    fn new(#[builder(required)] value: Option<T>) -> Self {
        Self(value)
    }
}

fn main() {
    let _ = Container::<u8>::builder().build();
}

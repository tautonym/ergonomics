struct Container<T>(T);

#[ergonomics::builder]
impl<T> Container<T> {
    #[builder]
    fn new(value: T) -> Self {
        Self(value)
    }
}

fn main() {
    let _ = Container::builder().value(1).value(2);
}

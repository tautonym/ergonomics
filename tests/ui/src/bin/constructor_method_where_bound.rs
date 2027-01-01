struct Container<T>(T);
struct NoClone;

#[ergonomics::builder]
impl<T> Container<T> {
    #[builder]
    fn new(value: T) -> Self
    where
        T: Clone,
    {
        Self(value)
    }
}

fn main() {
    let _ = Container::builder().value(NoClone).build();
}

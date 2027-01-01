mod selected {
    pub struct Container<T>(pub T);
}

mod unrelated {
    pub struct Container<T>(pub T);
}

#[ergonomics::builder]
impl<T> selected::Container<T> {
    #[builder]
    fn new(value: T) -> unrelated::Container<T> {
        unrelated::Container(value)
    }
}

fn main() {}

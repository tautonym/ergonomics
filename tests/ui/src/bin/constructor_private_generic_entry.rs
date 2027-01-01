mod private {
    pub struct Container<T>(T);

    #[ergonomics::builder]
    impl<T> Container<T> {
        #[builder]
        fn new(value: T) -> Self {
            Self(value)
        }
    }
}

fn main() {
    let _ = private::Container::<u8>::builder();
}

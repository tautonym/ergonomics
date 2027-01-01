mod component {
    struct Inner {
        value: u8,
    }
    pub struct Owner {
        inner: Inner,
    }

    #[ergonomics::forward(fields = inner, copy)]
    impl Owner {
        fn value(&self) -> u8;

        pub fn new() -> Self {
            Self {
                inner: Inner { value: 7 },
            }
        }
    }
}

fn main() {
    let _ = component::Owner::new().value();
}

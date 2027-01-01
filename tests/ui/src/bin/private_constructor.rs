mod domain {
    pub struct Value(u8);

    #[ergonomics::builder]
    impl Value {
        #[builder]
        fn new(value: u8) -> Self {
            Self(value)
        }
    }
}

fn main() {
    let _ = domain::Value::builder().value(1).build();
}

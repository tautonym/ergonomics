mod handles {
    struct Inner;
    impl Inner {
        fn value(&self) -> u8 {
            7
        }
    }
    pub struct Handle {
        inner: Inner,
    }
    #[ergonomics::delegate(to = inner)]
    impl Handle {
        fn value(&self) -> u8;
    }
    pub fn new() -> Handle {
        Handle { inner: Inner }
    }
}
fn main() {
    handles::new().value();
}

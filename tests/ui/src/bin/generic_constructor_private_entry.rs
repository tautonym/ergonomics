mod inside {
    pub struct Case;
    #[ergonomics::builder]
    impl Case {
        #[builder]
        fn new<T>(value: T) -> Self {
            let _ = value;
            Self
        }
    }
}
fn main() {
    let _ = inside::Case::builder::<u8>();
}

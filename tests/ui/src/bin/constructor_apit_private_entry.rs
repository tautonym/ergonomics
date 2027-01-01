mod model {
    pub struct Case;
    #[ergonomics::builder]
    impl Case {
        #[builder]
        fn new(value: impl AsRef<str>) -> Self {
            let _ = value;
            Self
        }
    }
}
fn main() {
    let _ = model::Case::builder().value("private").build();
}

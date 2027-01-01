struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: impl std::fmt::Display + ?Sized) {
        let _ = value;
    }
}
fn main() {}

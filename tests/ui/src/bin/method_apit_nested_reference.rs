struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run<'value>(&self, value: &'value impl std::fmt::Display) {
        let _ = value;
    }
}
fn main() {}

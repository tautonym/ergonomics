struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: Option<impl std::fmt::Display>) {
        let _ = value;
    }
}
fn main() {}

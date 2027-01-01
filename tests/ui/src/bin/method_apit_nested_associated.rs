struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, values: impl Iterator<Item = impl std::fmt::Display>) {
        let _ = values;
    }
}
fn main() {}

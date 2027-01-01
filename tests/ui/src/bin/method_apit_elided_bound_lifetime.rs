struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: impl Iterator<Item = &str>) {
        let _ = value;
    }
}
fn main() {}

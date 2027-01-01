struct Service;
#[ergonomics::builder]
impl Service {
    #[builder(method)]
    fn run(&self) {}
}
fn main() {}

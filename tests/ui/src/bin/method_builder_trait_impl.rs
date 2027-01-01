trait Run {
    fn run(&self);
}
struct Service;
#[ergonomics::builder]
impl Run for Service {
    #[builder]
    fn run(&self) {}
}
fn main() {}

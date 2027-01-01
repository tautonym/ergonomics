struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run<T: Clone>(&self, value: T) -> T {
        value.clone()
    }
}
fn main() {
    struct NotClone;
    Service(0).run_builder().value(NotClone).call();
}

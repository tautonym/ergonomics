struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run<T: Clone>(&self, value: impl Into<T>) -> T {
        value.into()
    }
}
fn main() {
    struct NotClone;
    let _ = Service.run_builder::<NotClone>();
}

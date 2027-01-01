struct Service<T>(T);
#[ergonomics::builder]
impl<T> Service<T> {
    #[builder]
    fn run<U>(&self, value: U) -> U {
        value
    }
}
fn main() {
    Service(1_u8).run_builder::<u8, u16>().value(2_u16).call();
}

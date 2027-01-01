struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run<ServiceRunBuilder>(&self, value: ServiceRunBuilder) -> ServiceRunBuilder {
        value
    }
}
fn main() {}

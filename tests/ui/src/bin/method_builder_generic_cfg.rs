struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run<#[cfg(all())] T>(&self, value: T) -> T {
        value
    }
}
fn main() {}

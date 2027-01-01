struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run<'value>(&self, value: impl AsRef<str> + use<'value>) {
        let _ = value;
    }
}
fn main() {}

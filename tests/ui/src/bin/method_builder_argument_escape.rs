struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn read<'a>(&self, value: &'a str) -> &'a str {
        value
    }
}
fn main() {
    let service = Service(0);
    let result = {
        let value = String::from("short");
        service.read_builder().value(value.as_str()).call()
    };
    let _ = result;
}

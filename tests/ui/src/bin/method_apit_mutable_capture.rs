struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, change: impl FnOnce()) {
        change();
    }
}
fn main() {
    let service = Service;
    let mut text = String::from("event");
    let builder = service.run_builder().change(|| text.push('s'));
    text.push('!');
    builder.call();
}

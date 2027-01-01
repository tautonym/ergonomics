macro_rules! item {
    () => {
        u8
    };
}
struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: impl Iterator<Item = item!()>) {
        let _ = value;
    }
}
fn main() {}

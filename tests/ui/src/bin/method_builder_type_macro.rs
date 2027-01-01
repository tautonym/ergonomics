macro_rules! word {
    () => {
        u8
    };
}
struct Service(u8);
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, value: word!()) -> u8 {
        value
    }
}
fn main() {}

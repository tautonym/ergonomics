#[derive(ergonomics::With)]
struct Config {
    #[with(validate = check, error = ())]
    value: u8,
}
impl Config {
    fn with_value(self, _: u8) -> Self {
        self
    }
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

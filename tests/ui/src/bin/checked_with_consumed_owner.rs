#[derive(ergonomics::With)]
struct Config {
    #[with(validate = check, error = ())]
    value: u8,
}
fn check(_: &u8) -> Result<(), ()> {
    Err(())
}
fn main() {
    let config = Config { value: 1 };
    let _ = config.with_value(0);
    let _ = config.with_value(2);
}

#[derive(ergonomics::With)]
struct Config {
    #[with(validate_with_owner = check, validate_with_owner = check, error = ())]
    value: u8,
}
fn check(_: &Config, _: &u8) -> Result<(), ()> {
    Ok(())
}
fn value(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

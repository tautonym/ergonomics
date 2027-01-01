#[derive(ergonomics::With)]
struct Config {
    #[with(validate = value, owner, error = ())]
    value: u8,
}
fn check(_: &Config, _: &u8) -> Result<(), ()> {
    Ok(())
}
fn value(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

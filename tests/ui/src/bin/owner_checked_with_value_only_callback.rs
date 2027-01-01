#[derive(ergonomics::With)]
struct Config {
    #[with(validate_with_owner = check, error = ())]
    value: u8,
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

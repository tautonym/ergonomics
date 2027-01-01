#[derive(ergonomics::With)]
#[with(validate = check, error = ())]
struct Config {
    value: u8,
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

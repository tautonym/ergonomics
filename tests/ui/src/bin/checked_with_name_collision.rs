#[derive(ergonomics::With)]
struct Config {
    #[with(validate = check, error = ())]
    value: u8,
    #[with(name = with_value)]
    other: u8,
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

#[derive(ergonomics::With)]
struct Config {
    #[with(validate = check, error = ())]
    value: u8,
}
fn check(_: &u8) -> Result<bool, ()> {
    Ok(true)
}
fn main() {}

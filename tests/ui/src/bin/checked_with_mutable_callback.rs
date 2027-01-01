#[derive(ergonomics::With)]
struct Config {
    #[with(validate = check, error = ())]
    value: u8,
}
fn check(_: &mut u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

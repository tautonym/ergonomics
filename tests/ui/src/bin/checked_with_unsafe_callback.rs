#[derive(ergonomics::With)]
struct Config {
    #[with(validate = check, error = ())]
    value: u8,
}
unsafe fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

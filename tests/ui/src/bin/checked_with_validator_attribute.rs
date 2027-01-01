#[derive(ergonomics::With)]
struct Config {
    #[with(validate = #[allow(dead_code)] check, error = ())]
    value: u8,
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

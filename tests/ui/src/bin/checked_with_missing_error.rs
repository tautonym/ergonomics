#[derive(ergonomics::With)]
struct Config {
    #[with(validate = check)]
    value: u8,
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

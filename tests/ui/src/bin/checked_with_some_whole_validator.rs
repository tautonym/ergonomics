#[derive(ergonomics::With)]
struct Config {
    #[with(some, validate = check, error = ())]
    value: Option<u8>,
}
fn check(_: &Option<u8>) -> Result<(), ()> {
    Ok(())
}
fn main() {}

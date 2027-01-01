#[derive(ergonomics::With)]
struct Config {
    #[with(validate_with_owner = check, error = ())]
    value: u8,
}
async fn check(_: &Config, _: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

#[derive(ergonomics::With)]
struct Config {
    #[with(some, validate_with_owner = check, error = ())]
    value: Option<String>,
}
fn check(_: &Config, _: &Option<String>) -> Result<(), ()> {
    Ok(())
}
fn main() {}

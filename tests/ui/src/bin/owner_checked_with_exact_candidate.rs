#[derive(ergonomics::With)]
struct Config {
    #[with(validate_with_owner = check, error = ())]
    value: String,
}
fn check(_: &Config, _: &str) -> Result<(), ()> {
    Ok(())
}
fn main() {
    let _ = Config {
        value: String::new(),
    }
    .with_value("candidate");
}

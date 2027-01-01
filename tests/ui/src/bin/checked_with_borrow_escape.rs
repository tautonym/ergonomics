#[derive(ergonomics::With)]
struct Config {
    #[with(validate = check, error = &'static str)]
    value: String,
}
fn check(value: &str) -> Result<(), &str> {
    Err(value)
}
fn main() {}

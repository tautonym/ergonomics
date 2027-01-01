#[derive(ergonomics::With)]
struct Config {
    #[with(validate = check, error = ())]
    value: String,
}
fn check(_: String) -> Result<(), ()> {
    Ok(())
}
fn main() {}

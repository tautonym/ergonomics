#[derive(ergonomics::With)]
struct Config {
    #[with(validate_with_owner = reject, error = ())]
    value: String,
}
fn reject(_: &Config, _: &String) -> Result<(), ()> {
    Err(())
}
fn main() {
    let candidate = String::from("candidate");
    let _ = Config {
        value: String::new(),
    }
    .with_value(candidate);
    drop(candidate);
}

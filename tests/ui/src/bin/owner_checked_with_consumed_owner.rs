#[derive(ergonomics::With)]
struct Config {
    #[with(validate_with_owner = reject, error = ())]
    value: String,
}
fn reject(_: &Config, _: &String) -> Result<(), ()> {
    Err(())
}
fn main() {
    let owner = Config {
        value: String::new(),
    };
    let _ = owner.with_value(String::from("candidate"));
    drop(owner);
}

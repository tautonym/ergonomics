#[derive(ergonomics::With)]
struct Config {
    #[with(validate = check, error = ())]
    value: u8,
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {
    let _: Config = Config { value: 1 }.with_value(2);
}

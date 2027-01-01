#[derive(ergonomics::With)]
struct Config {
    #[with(const_fn, validate = check, error = ())]
    value: u8,
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

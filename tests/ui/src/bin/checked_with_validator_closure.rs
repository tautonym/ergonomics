#[derive(ergonomics::With)]
struct Config {
    #[with(validate = |_: &u8| Ok(()), error = ())]
    value: u8,
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

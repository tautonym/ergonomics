#[derive(ergonomics::With)]
struct Config<#[with(validate = check, error = ())] T> {
    value: T,
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

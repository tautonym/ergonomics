trait Limit {}
#[derive(ergonomics::With)]
struct Config<T> {
    #[with(validate_with_owner = check, error = ())]
    value: T,
}
fn check<T: Limit>(_: &Config<T>, _: &T) -> Result<(), ()> {
    Ok(())
}
fn main() {}

#[derive(ergonomics::With)]
struct Config<T: Clone> {
    #[with(validate_with_owner = check, error = ())]
    value: T,
}
fn check<T: Clone>(_: &Config<T>, _: &T) -> Result<(), ()> {
    Ok(())
}
struct Opaque;
fn main() {
    let _ = Config { value: Opaque };
}

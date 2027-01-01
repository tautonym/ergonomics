#[derive(ergonomics::With)]
struct Config<'a> {
    #[with(validate_with_owner = check, error = &'a str)]
    value: String,
    external: &'a (),
}
fn check<'a>(owner: &'a Config<'a>, _: &String) -> Result<(), &'a str> {
    Err(owner.value.as_str())
}
fn main() {}

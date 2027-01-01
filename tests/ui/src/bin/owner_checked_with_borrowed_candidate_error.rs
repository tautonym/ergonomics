#[derive(ergonomics::With)]
struct Config<'a> {
    #[with(validate_with_owner = check, error = &'a str)]
    value: String,
    external: &'a (),
}
fn check<'a>(_: &Config<'a>, candidate: &'a String) -> Result<(), &'a str> {
    Err(candidate.as_str())
}
fn main() {}

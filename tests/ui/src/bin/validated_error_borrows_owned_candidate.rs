#[derive(ergonomics::Validated)]
#[validated(validate(check), error = &'static str)]
struct Checked(String);
fn check(value: &String) -> Result<(), &str> {
    Err(value.as_str())
}
fn main() {
    let _value = Checked::new(String::from("temporary"));
}

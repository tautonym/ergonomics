#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked(u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {
    let value = Checked::new(1).unwrap();
    let _: &u8 = value.as_ref();
}

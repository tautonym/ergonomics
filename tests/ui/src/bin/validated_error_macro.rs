macro_rules! shape {
    () => {
        u8
    };
}
#[derive(ergonomics::Validated)]
#[validated(validate(check), error = shape!())]
struct Checked(u8);
fn check(_: &u8) -> Result<(), u8> {
    Ok(())
}
fn main() {}

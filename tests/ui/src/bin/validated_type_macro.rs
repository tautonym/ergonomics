macro_rules! shape {
    () => {
        u8
    };
}
#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked(shape!());
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

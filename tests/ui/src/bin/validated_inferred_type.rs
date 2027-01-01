#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked(_);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn main() {}

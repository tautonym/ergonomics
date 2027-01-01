#[derive(ergonomics::Validated)]
#[validated(normalize(normalize), validate(check), error = ())]
struct Checked(u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
fn normalize(value: u8) -> Result<u8, ()> {
    Ok(value)
}

fn main() {}

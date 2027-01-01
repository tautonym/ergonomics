#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
#[validated(validate(check), error = ())]
struct Checked(u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

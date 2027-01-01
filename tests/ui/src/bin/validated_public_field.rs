#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked(pub u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

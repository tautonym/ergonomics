#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked(u8);
fn check(_: &mut u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

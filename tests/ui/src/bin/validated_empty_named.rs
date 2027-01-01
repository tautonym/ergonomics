#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked {}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

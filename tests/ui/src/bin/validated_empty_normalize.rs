#[derive(ergonomics::Validated)]
#[validated(normalize(), validate(check), error = ())]
struct Checked(u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

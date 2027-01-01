#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked(u8);
fn check(_: &u8) -> Result<(), u8> {
    Err(7)
}

fn main() {}

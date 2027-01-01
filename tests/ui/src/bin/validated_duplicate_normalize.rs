#[derive(ergonomics::Validated)]
#[validated(normalize(core::convert::identity), normalize(core::convert::identity), validate(check), error = ())]
struct Checked(u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

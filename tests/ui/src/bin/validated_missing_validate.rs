#[derive(ergonomics::Validated)]
#[validated(error = ())]
struct Checked(u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

#[derive(ergonomics::Validated)]
#[validated(validate(check), error = (), into = true)]
struct Checked(u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

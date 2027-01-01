#[derive(ergonomics::Validated)]
#[validated(validate(check), error = (), into(String))]
struct Checked(u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

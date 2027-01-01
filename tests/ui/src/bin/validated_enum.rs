#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
enum Checked {
    Value(u8),
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

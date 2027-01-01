#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
union Checked {
    value: u8,
}
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

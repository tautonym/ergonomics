#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked<#[validated] T>(T);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

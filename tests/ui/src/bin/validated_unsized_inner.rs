#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked(str);
fn check(_: &str) -> Result<(), ()> {
    Ok(())
}

fn main() {}

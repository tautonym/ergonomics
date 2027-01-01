#[derive(ergonomics::Validated)]
#[validated(normalize(normalize), validate(check), error = ())]
struct Checked(u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
async fn normalize(value: u8) -> u8 {
    value
}

fn main() {}

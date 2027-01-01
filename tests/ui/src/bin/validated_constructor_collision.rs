#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked(u8);
fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}
impl Checked {
    fn new(value: u8) -> Self {
        Self(value)
    }
}

fn main() {}

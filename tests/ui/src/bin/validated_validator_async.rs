#[derive(ergonomics::Validated)]
#[validated(validate(check), error = ())]
struct Checked(u8);
async fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

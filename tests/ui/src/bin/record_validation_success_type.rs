#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(check)] u8);
fn check(_: &u8) -> Result<u8, ()> {
    Ok(1)
}

fn main() {}

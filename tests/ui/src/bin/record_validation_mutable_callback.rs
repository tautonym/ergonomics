#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(check)] u8);
fn check(_: &mut u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

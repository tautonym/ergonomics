#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(check)] u8);
async fn check(_: &u8) -> Result<(), ()> {
    Ok(())
}

fn main() {}

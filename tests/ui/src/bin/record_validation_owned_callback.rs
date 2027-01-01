#[derive(ergonomics::Validate)]
#[validate(error = (), check(check))]
struct Record;
fn check(_: Record) -> Result<(), ()> {
    Ok(())
}

fn main() {}

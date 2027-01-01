#[derive(ergonomics::Validate)]
#[validate(error = (), check(|| Ok(())))]
struct Record;

fn main() {}

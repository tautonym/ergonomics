#[derive(ergonomics::Validate)]
#[validate(error = (), check(first), check(second))]
struct Record;

fn main() {}

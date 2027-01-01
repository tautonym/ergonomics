#[derive(ergonomics::Validate)]
#[validate(error = (), check(check), name = first, name = second)]
struct Record;

fn main() {}

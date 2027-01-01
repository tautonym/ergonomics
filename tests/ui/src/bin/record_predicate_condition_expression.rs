#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(predicate = true, error = ())] u8);

fn main() {}

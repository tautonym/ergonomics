#[derive(ergonomics::Validate)]
#[validate(error = u8)]
struct Record(#[validate(predicate = |value| *value > 0, error = *value)] u8);

fn main() {}

#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(predicate = |value| *value > 0)] u8);

fn main() {}

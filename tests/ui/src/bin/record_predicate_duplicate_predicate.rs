#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(predicate = |value| *value > 0, predicate = |_| true, error = ())] u8);

fn main() {}

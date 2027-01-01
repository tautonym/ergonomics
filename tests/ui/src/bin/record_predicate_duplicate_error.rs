#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(predicate = |_| true, error = (), error = ())] u8);

fn main() {}

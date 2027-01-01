#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(predicate = |_| true, error = (), message = "bad")] u8);

fn main() {}

#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(predicate = |_| Ok::<(), ()>(()), error = ())] u8);

fn main() {}

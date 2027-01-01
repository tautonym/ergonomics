#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(error = ())] u8);

fn main() {}

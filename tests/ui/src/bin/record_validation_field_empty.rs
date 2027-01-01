#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate()] u8);

fn main() {}

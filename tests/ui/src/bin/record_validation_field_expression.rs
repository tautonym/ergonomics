#[derive(ergonomics::Validate)]
#[validate(error = ())]
struct Record(#[validate(check())] u8);

fn main() {}

#[derive(ergonomics::Validate)]
#[repr(C, packed(2))]
#[validate(error = (), check(check))]
struct Record(u16);

fn main() {}

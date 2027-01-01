struct NoEquality;
#[derive(ergonomics::PartialEq)]
struct Key(NoEquality);
fn main() {}

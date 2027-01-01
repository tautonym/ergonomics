#[derive(ergonomics::PartialEq)]
#[partial_eq(bound = "T: PartialEq")]
struct Key<T>(T);
fn main() {}

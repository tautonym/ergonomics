#[derive(ergonomics::PartialEq)]
#[partial_eq(bound())]
struct Key<T>(T);
fn main() {}

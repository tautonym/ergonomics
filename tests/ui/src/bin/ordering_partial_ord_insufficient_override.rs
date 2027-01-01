#[derive(ergonomics::PartialEq, ergonomics::PartialOrd)]
#[partial_ord(bound())]
struct Key<T>(T);
fn main() {}

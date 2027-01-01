#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
#[ord(bound())]
struct Key<T>(T);
fn main() {}

#[derive(ergonomics::PartialEq, ergonomics::Eq)]
#[eq(bound(T: PartialEq))]
struct Key<T>(T);
fn main() {}

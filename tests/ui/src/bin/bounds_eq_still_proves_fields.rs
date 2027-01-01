trait WeakEquality: PartialEq {}
impl<T: PartialEq> WeakEquality for T {}

#[derive(PartialEq, ergonomics::Eq)]
#[eq(bound(T: WeakEquality))]
struct Record<T>(T);

fn main() {}

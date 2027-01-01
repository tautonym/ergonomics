trait OrderingCapability: Ord {}
impl<T: Ord> OrderingCapability for T {}

#[derive(PartialEq, Eq, ergonomics::Ord)]
#[ord(bound(T: OrderingCapability))]
struct Key<T>(T);

impl<T: Ord> PartialOrd for Key<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    assert!(Key(3) < Key(5));
}

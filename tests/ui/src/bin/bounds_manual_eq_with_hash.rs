trait HashCapability: core::hash::Hash {}
impl<T: core::hash::Hash> HashCapability for T {}

#[derive(ergonomics::Hash)]
#[hash(bound(T: HashCapability))]
struct Key<T>(T);

impl<T: PartialEq> PartialEq for Key<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T: Eq> Eq for Key<T> {}

fn main() {
    assert!(Key(5) == Key(5));
}

struct NoHash;
#[derive(ergonomics::Hash)]
enum Key<T> {
    Ready,
    Value(T),
}
fn main() {
    let key = Key::<NoHash>::Ready;
    let mut state = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&key, &mut state);
}

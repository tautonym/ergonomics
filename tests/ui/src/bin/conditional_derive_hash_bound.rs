struct Opaque;

#[derive(ergonomics::Hash)]
struct Selected<T> {
    #[cfg(all())]
    value: T,
}

fn main() {
    let value = Selected { value: Opaque };
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    core::hash::Hash::hash(&value, &mut hasher);
}

#[derive(ergonomics::Hash)]
enum Key {
    #[hash(bound())]
    Value(u8),
}
fn main() {}

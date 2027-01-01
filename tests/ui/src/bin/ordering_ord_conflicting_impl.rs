#[derive(PartialEq, Eq, PartialOrd, ergonomics::Ord)]
struct Key(u8);
impl Ord for Key {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}
fn main() {}

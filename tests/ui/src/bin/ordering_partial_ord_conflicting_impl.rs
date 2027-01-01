#[derive(PartialEq, ergonomics::PartialOrd)]
struct Key(u8);
impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}
fn main() {}

#[derive(PartialEq, PartialOrd, ergonomics::Ord)]
#[ord(bound())]
struct Key(f64);
impl Eq for Key {}
fn main() {}

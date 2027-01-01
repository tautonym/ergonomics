#[derive(ergonomics::PartialEq, ergonomics::Eq)]
struct Key(u8);
const EXPECTED: Key = Key(7);
fn main() {
    let value = Key(7);
    let _ = match value {
        EXPECTED => true,
        _ => false,
    };
}

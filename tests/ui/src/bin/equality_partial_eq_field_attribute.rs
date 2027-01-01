#[derive(ergonomics::PartialEq)]
struct Key {
    #[partial_eq(bound())]
    value: u8,
}
fn main() {}

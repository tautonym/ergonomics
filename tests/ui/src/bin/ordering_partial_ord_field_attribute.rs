#[derive(ergonomics::PartialOrd)]
struct Key(#[partial_ord(bound())] u8);
fn main() {}

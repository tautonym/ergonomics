#[derive(PartialEq, ergonomics::Eq)]
struct Key(#[eq(bound())] u8);
fn main() {}

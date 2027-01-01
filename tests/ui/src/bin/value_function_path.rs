#[derive(ergonomics::Value)]
#[value(try_from = |value| Ok(Self(value)), error = ())]
struct Value(u8);
fn main() {}

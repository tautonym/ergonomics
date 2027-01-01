#[derive(ergonomics::Debug)]

struct Value(#[debug(summary = core::clone::Clone::clone, unquoted)] u8);
fn main() {}

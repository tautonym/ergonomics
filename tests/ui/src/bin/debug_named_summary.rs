#[derive(ergonomics::Debug)]
#[debug(named)]
struct Value(#[debug(summary = core::clone::Clone::clone)] u8);
fn main() {}

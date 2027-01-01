#[derive(ergonomics::Debug)]
#[debug(named)]
struct Value(#[debug(redact)] u8);
fn main() {}

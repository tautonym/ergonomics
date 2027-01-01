#[derive(ergonomics::Debug)]

struct Value(#[debug(redact, unquoted = true)] u8);
fn main() {}

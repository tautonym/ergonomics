#[derive(ergonomics::Debug)]

struct Value(#[debug(redact, unquoted())] u8);
fn main() {}

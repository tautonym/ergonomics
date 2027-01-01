#[derive(ergonomics::Debug)]

struct Value(#[debug(redact = true, unquoted)] u8);
fn main() {}

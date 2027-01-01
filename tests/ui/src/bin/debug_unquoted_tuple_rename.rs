#[derive(ergonomics::Debug)]

struct Value(#[debug(redact, unquoted, rename = "value")] u8);
fn main() {}

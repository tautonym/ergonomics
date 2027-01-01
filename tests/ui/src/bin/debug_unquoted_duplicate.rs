#[derive(ergonomics::Debug)]

struct Value(#[debug(redact, unquoted, unquoted)] u8);
fn main() {}

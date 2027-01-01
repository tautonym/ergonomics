#[derive(ergonomics::Debug)]

struct Value(#[debug(redact, unquoted, flatten(count))] u8);
fn main() {}

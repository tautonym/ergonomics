#[derive(ergonomics::Debug)]
#[debug(named)]
struct Value(#[debug(redact, unquoted)] u8);
fn main() {}

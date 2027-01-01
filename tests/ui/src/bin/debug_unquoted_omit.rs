#[derive(ergonomics::Debug)]

struct Value(#[debug(omit, unquoted)] u8);
fn main() {}

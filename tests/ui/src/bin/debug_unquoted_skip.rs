#[derive(ergonomics::Debug)]

struct Value(#[debug(skip, unquoted)] u8);
fn main() {}

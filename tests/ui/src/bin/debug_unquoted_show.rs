#[derive(ergonomics::Debug)]

struct Value(#[debug(show, unquoted)] u8);
fn main() {}

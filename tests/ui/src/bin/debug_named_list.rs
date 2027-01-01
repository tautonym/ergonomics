#[derive(ergonomics::Debug)]
#[debug(named())]
struct Value(#[debug(skip)] u8);
fn main() {}

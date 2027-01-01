#[derive(ergonomics::Debug)]
#[debug(named, named)]
struct Value(#[debug(skip)] u8);
fn main() {}

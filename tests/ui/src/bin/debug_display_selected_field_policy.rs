#[derive(ergonomics::Debug)]
#[debug(display)]
struct Value(#[cfg_attr(all(), debug(omit))] u8);
fn main() {}

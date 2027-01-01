#[derive(ergonomics::Value)]
#[value(from)]
struct Empty(#[cfg(any())] u8);

fn main() {}

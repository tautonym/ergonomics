#[derive(Clone, ergonomics::Copy)]
struct Wrapper(#[copy(bound())] u8);

fn main() {}

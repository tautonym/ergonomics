#[derive(ergonomics::Clone)]
struct Wrapper(#[clone(bound())] u8);

fn main() {}

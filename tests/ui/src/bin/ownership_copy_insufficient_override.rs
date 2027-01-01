#[derive(ergonomics::Clone, ergonomics::Copy)]
#[copy(bound())]
struct Wrapper<T>(T);

fn main() {}

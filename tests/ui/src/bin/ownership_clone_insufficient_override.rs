#[derive(ergonomics::Clone)]
#[clone(bound())]
struct Wrapper<T>(T);

fn main() {}

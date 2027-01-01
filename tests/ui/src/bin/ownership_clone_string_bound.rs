#[derive(ergonomics::Clone)]
#[clone(bound = "T: Clone")]
struct Wrapper<T>(T);

fn main() {}
